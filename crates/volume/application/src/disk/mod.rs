use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use volume_core_checksum::checksum::Checksum;
use volume_core_configuration::section::Section;
use volume_core_label::disk_area::DiskArea;
use volume_core_label::physical_volume_label::PhysicalVolumeLabel;
use volume_core_label::physical_volume_label::SCAN_SIZE;
use volume_core_metadata_area::header::HEADER_SIZE;
use volume_core_metadata_area::header::Header;
use volume_core_volume_group::linear_volume::LinearVolume;
use volume_core_volume_group::linear_volume::parts::LinearVolumeParts;
use volume_core_volume_group::visibility::Visibility;
use volume_core_volume_group::volume_group::VolumeGroup;

use crate::Error;
use crate::inventory::Inventory;
use crate::inventory::parts::InventoryParts;
use crate::port::disk_reading::DiskReading;
use crate::refusal::Refusal;
use crate::refusal::parts::RefusalParts;

const TEXT_END: u8 = 0;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Disk<Reading> {
    disk_reading: Reading,
}

impl<Reading> From<Reading> for Disk<Reading> {
    fn from(disk_reading: Reading) -> Self {
        Self { disk_reading }
    }
}

impl<Reading: DiskReading> Disk<Reading> {
    fn try_read(&self, offset: u64, buffer: &mut [u8]) -> Result<(), Error> {
        self.disk_reading
            .try_read_disk(offset, buffer)
            .map_err(|error| Error::DiskRead {
                offset,
                length: buffer.len(),
                error,
            })
    }

    pub fn try_read_label(&self) -> Result<PhysicalVolumeLabel, Error> {
        let mut scan = vec![0u8; SCAN_SIZE];
        self.try_read(0, &mut scan)?;
        let label = PhysicalVolumeLabel::try_from(scan.as_slice())?;
        Ok(label)
    }

    fn try_read_text(&self, area: &DiskArea) -> Result<Vec<u8>, Error> {
        let mut header_bytes = vec![0u8; HEADER_SIZE];
        self.try_read(area.offset(), &mut header_bytes)?;
        let header = Header::try_from(header_bytes.as_slice())?;
        let location = header
            .maybe_text_location()
            .ok_or(Error::MetadataAreaAbsence)?;
        let size = location.size();
        let length = usize::try_from(size).map_err(|_| Error::TextSizeExcess { size })?;
        let mut text = Vec::with_capacity(length);
        for span in header.try_text_spans(location)? {
            let span_length =
                usize::try_from(span.length()).map_err(|_| Error::TextSizeExcess { size })?;
            let offset = area
                .offset()
                .checked_add(span.offset())
                .ok_or(Error::TextSizeExcess { size })?;
            let mut part = vec![0u8; span_length];
            self.try_read(offset, &mut part)?;
            text.extend_from_slice(&part);
        }
        let stored = location.checksum();
        let computed = Checksum::from(text.as_slice());
        if stored != computed {
            return Err(Error::TextChecksumMismatch { stored, computed });
        }
        if let Some(end) = text.iter().position(|byte| *byte == TEXT_END) {
            text.truncate(end);
        }
        Ok(text)
    }

    fn try_volume_group(&self, label: &PhysicalVolumeLabel) -> Result<VolumeGroup, Error> {
        let mut first_error = None;
        for area in label.metadata_areas() {
            match self.try_read_text(area) {
                Ok(text) => {
                    let source = String::from_utf8(text).map_err(|_| Error::TextEncoding)?;
                    let root = Section::try_from(source.as_str())?;
                    let volume_group = VolumeGroup::try_from(&root)?;
                    return Ok(volume_group);
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        let error = first_error.unwrap_or(Error::MetadataAreaAbsence);
        Err(error)
    }

    pub fn try_discover_volumes(&self) -> Result<Inventory, Error> {
        let label = self.try_read_label()?;
        let volume_group = self.try_volume_group(&label)?;
        let identifier = label.identifier();
        let physical_volume =
            volume_group
                .maybe_physical_volume(identifier)
                .ok_or(Error::PhysicalVolumeAbsence {
                    identifier: *identifier,
                })?;
        let mut volumes = Vec::new();
        let mut refusals = Vec::new();
        for logical_volume in volume_group.logical_volumes() {
            match logical_volume.visibility() {
                Visibility::Visible => {}
                Visibility::Hidden => continue,
            }
            let parts = LinearVolumeParts {
                volume_group: &volume_group,
                logical_volume,
                physical_volume,
            };
            match LinearVolume::try_from(parts) {
                Ok(volume) => volumes.push(volume),
                Err(error) => {
                    let refusal_parts = RefusalParts {
                        name: String::from(logical_volume.name()),
                        error,
                    };
                    refusals.push(Refusal::from(refusal_parts));
                }
            }
        }
        let parts = InventoryParts { volumes, refusals };
        Ok(Inventory::from(parts))
    }

    pub fn try_read_volume(
        &self,
        volume: &LinearVolume,
        offset: u64,
        buffer: &mut [u8],
    ) -> Result<(), Error> {
        let length = buffer.len();
        let size = volume.size();
        let excess = Error::VolumeRangeExcess {
            offset,
            length,
            size,
        };
        let buffer_bytes = u64::try_from(length).map_err(|_| excess.clone())?;
        let end_offset = offset.checked_add(buffer_bytes).ok_or(excess.clone())?;
        if end_offset > size {
            return Err(excess);
        }
        let mut position = offset;
        let mut start = 0usize;
        while start < length {
            let mapping = volume.maybe_mapping(position).ok_or(excess.clone())?;
            let remainder = u64::try_from(length - start).map_err(|_| excess.clone())?;
            let chunk_length = remainder.min(mapping.length());
            let chunk_size = usize::try_from(chunk_length).map_err(|_| excess.clone())?;
            let end = start + chunk_size;
            let chunk = buffer.get_mut(start..end).ok_or(excess.clone())?;
            self.try_read(mapping.disk_offset(), chunk)?;
            position += chunk_length;
            start = end;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use volume_core_identifier::identifier::Identifier;

    use super::*;
    use crate::disk_error::DiskError;
    use crate::fixture::disk_image::AREA_START;
    use crate::fixture::disk_image::DiskImage;
    use crate::fixture::disk_image::EXTENT_SIZE;
    use crate::fixture::disk_image::IDENTIFIER;
    use crate::fixture::disk_image::TEXT_OFFSET;
    use crate::fixture::failing_disk::FailingDisk;

    fn names(volumes: &[LinearVolume]) -> Vec<&str> {
        volumes.iter().map(LinearVolume::name).collect()
    }

    #[test]
    fn discovery_yields_the_visible_linear_volumes_and_refuses_the_others() -> Result<(), Error> {
        let disk = Disk::from(DiskImage::from(IDENTIFIER));

        let inventory = disk.try_discover_volumes()?;

        let refusal_names: Vec<&str> = inventory.refusals().iter().map(Refusal::name).collect();
        assert_eq!(names(inventory.volumes()), vec!["boot"]);
        assert_eq!(refusal_names, vec!["mirror"]);
        Ok(())
    }

    #[test]
    fn a_read_across_two_runs_reads_from_both_extents() -> Result<(), Error> {
        let disk = Disk::from(DiskImage::from(IDENTIFIER));
        let inventory = disk.try_discover_volumes()?;
        let volumes = inventory.into_volumes();
        let mut buffer = [0u8; 4];
        let offset = 2 * EXTENT_SIZE - 2;

        let result = volumes
            .first()
            .map(|volume| disk.try_read_volume(volume, offset, &mut buffer));

        assert_eq!(result, Some(Ok(())));
        assert_eq!(buffer, [5, 5, 0, 0]);
        Ok(())
    }

    #[test]
    fn a_read_beyond_the_volume_is_refused() -> Result<(), Error> {
        let disk = Disk::from(DiskImage::from(IDENTIFIER));
        let inventory = disk.try_discover_volumes()?;
        let volumes = inventory.into_volumes();
        let mut buffer = [0u8; 8];
        let offset = 3 * EXTENT_SIZE - 4;

        let result = volumes
            .first()
            .map(|volume| disk.try_read_volume(volume, offset, &mut buffer));

        let error = Error::VolumeRangeExcess {
            offset,
            length: 8,
            size: 3 * EXTENT_SIZE,
        };
        assert_eq!(result, Some(Err(error)));
        Ok(())
    }

    #[test]
    fn a_metadata_text_with_a_changed_byte_is_refused_by_its_checksum() {
        let mut image = DiskImage::from(IDENTIFIER);
        image.flip(AREA_START + TEXT_OFFSET + 3);
        let disk = Disk::from(image);

        let inventory = disk.try_discover_volumes();

        assert!(matches!(inventory, Err(Error::TextChecksumMismatch { .. })));
    }

    #[test]
    fn a_disk_without_a_label_is_refused() {
        let mut image = DiskImage::from(IDENTIFIER);
        image.flip(512);
        let disk = Disk::from(image);

        let label = disk.try_read_label();

        let error = volume_core_label::Error::LabelAbsence;
        assert_eq!(label, Err(Error::Label { error }));
    }

    #[test]
    fn an_error_of_the_disk_is_kept() {
        let disk_error = DiskError::from(7);
        let disk = Disk::from(FailingDisk::from(disk_error));

        let label = disk.try_read_label();

        let error = Error::DiskRead {
            offset: 0,
            length: SCAN_SIZE,
            error: disk_error,
        };
        assert_eq!(label, Err(error));
    }

    #[test]
    fn a_label_of_a_physical_volume_outside_the_metadata_is_refused()
    -> Result<(), volume_core_identifier::Error> {
        let other = b"Tg5hNs2kWqPz8xLr4vCy6mBd3eFj7uHa".as_slice();
        let identifier = Identifier::try_from(other)?;
        let disk = Disk::from(DiskImage::from(other));

        let inventory = disk.try_discover_volumes();

        assert_eq!(inventory, Err(Error::PhysicalVolumeAbsence { identifier }));
        Ok(())
    }
}

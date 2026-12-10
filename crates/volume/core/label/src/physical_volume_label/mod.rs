use alloc::vec::Vec;

use volume_core_checksum::checksum::Checksum;
use volume_core_identifier::identifier::Identifier;
use volume_core_record::record::Record;

use crate::Error;
use crate::disk_area::DiskArea;
use crate::disk_area::parts::DiskAreaParts;

pub const SCAN_SIZE: usize = 4 * SECTOR_SIZE;

const SECTOR_SIZE: usize = 512;
const SECTOR_COUNT: u8 = 4;
const LABEL_MARK: &[u8] = b"LABELONE";
const LABEL_TYPE: &[u8] = b"LVM2 001";
const SECTOR_FIELD: usize = 8;
const CHECKSUM_FIELD: usize = 16;
const OFFSET_FIELD: usize = 20;
const TYPE_FIELD: usize = 24;
const HEADER_START: usize = 32;
const IDENTIFIER_LENGTH: usize = 32;
const DEVICE_SIZE_FIELD: usize = 32;
const AREA_LIST_FIELD: usize = 40;
const AREA_LENGTH: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PhysicalVolumeLabel {
    identifier: Identifier,
    device_size: u64,
    data_areas: Vec<DiskArea>,
    metadata_areas: Vec<DiskArea>,
}

impl TryFrom<&[u8]> for PhysicalVolumeLabel {
    type Error = Error;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        let scan = Record::from(bytes);
        for sector in 0..SECTOR_COUNT {
            let start = usize::from(sector) * SECTOR_SIZE;
            let sector_bytes = scan.try_bytes(start, SECTOR_SIZE)?;
            if sector_bytes.starts_with(LABEL_MARK) {
                let record = Record::from(sector_bytes);
                let expectation = u64::from(sector);
                return Self::try_from_sector(record, expectation);
            }
        }
        Err(Error::LabelAbsence)
    }
}

impl PhysicalVolumeLabel {
    fn try_from_sector(record: Record<'_>, expectation: u64) -> Result<Self, Error> {
        let stored_sector = record.try_u64(SECTOR_FIELD)?;
        if stored_sector != expectation {
            return Err(Error::SectorMismatch {
                sector: stored_sector,
                expectation,
            });
        }
        let stored_value = record.try_u32(CHECKSUM_FIELD)?;
        let stored = Checksum::from(stored_value);
        let covered = record.try_bytes(OFFSET_FIELD, SECTOR_SIZE - OFFSET_FIELD)?;
        let computed = Checksum::from(covered);
        if stored != computed {
            return Err(Error::ChecksumMismatch { stored, computed });
        }
        let label_type = record.try_bytes(TYPE_FIELD, LABEL_TYPE.len())?;
        if label_type != LABEL_TYPE {
            return Err(Error::TypeRefusal);
        }
        let offset = record.try_u32(OFFSET_FIELD)?;
        let offset_refusal = Error::HeaderOffsetRefusal { offset };
        let header_start = usize::try_from(offset).map_err(|_| offset_refusal.clone())?;
        if !(HEADER_START..SECTOR_SIZE).contains(&header_start) {
            return Err(offset_refusal);
        }
        let identifier_bytes = record.try_bytes(header_start, IDENTIFIER_LENGTH)?;
        let identifier = Identifier::try_from(identifier_bytes)?;
        let device_size = record.try_u64(header_start + DEVICE_SIZE_FIELD)?;
        let data_start = header_start + AREA_LIST_FIELD;
        let data_areas = Self::try_areas(record, data_start)?;
        let metadata_start = data_start + (data_areas.len() + 1) * AREA_LENGTH;
        let metadata_areas = Self::try_areas(record, metadata_start)?;
        Ok(Self {
            identifier,
            device_size,
            data_areas,
            metadata_areas,
        })
    }

    fn try_areas(record: Record<'_>, start: usize) -> Result<Vec<DiskArea>, Error> {
        let mut areas = Vec::new();
        let mut position = start;
        loop {
            let offset = record.try_u64(position)?;
            if offset == 0 {
                return Ok(areas);
            }
            let size = record.try_u64(position + 8)?;
            let parts = DiskAreaParts { offset, size };
            areas.push(DiskArea::from(parts));
            position += AREA_LENGTH;
        }
    }

    #[must_use]
    pub fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    #[must_use]
    pub fn device_size(&self) -> u64 {
        self.device_size
    }

    #[must_use]
    pub fn data_areas(&self) -> &[DiskArea] {
        &self.data_areas
    }

    #[must_use]
    pub fn metadata_areas(&self) -> &[DiskArea] {
        &self.metadata_areas
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    const IDENTIFIER: &[u8] = b"Lw4vPhm1d0xN3dGkTq7yZ2cRb8sAe5Fu";
    const DEVICE_SIZE: u64 = 47_185_920;
    const DATA_START: u64 = 1_048_576;
    const METADATA_START: u64 = 4096;
    const METADATA_SIZE: u64 = 1_044_480;

    fn seal(label: &mut [u8]) {
        let checksum = Checksum::from(&label[20..]);
        label[16..20].copy_from_slice(&checksum.value().to_le_bytes());
    }

    fn label_scan(sector: u8) -> Vec<u8> {
        let start = usize::from(sector) * SECTOR_SIZE;
        let mut scan = vec![0u8; SCAN_SIZE];
        let label = &mut scan[start..start + SECTOR_SIZE];
        label[..8].copy_from_slice(LABEL_MARK);
        label[8..16].copy_from_slice(&u64::from(sector).to_le_bytes());
        label[20..24].copy_from_slice(&32u32.to_le_bytes());
        label[24..32].copy_from_slice(LABEL_TYPE);
        label[32..64].copy_from_slice(IDENTIFIER);
        label[64..72].copy_from_slice(&DEVICE_SIZE.to_le_bytes());
        label[72..80].copy_from_slice(&DATA_START.to_le_bytes());
        label[104..112].copy_from_slice(&METADATA_START.to_le_bytes());
        label[112..120].copy_from_slice(&METADATA_SIZE.to_le_bytes());
        seal(label);
        scan
    }

    fn area(offset: u64, size: u64) -> DiskArea {
        let parts = DiskAreaParts { offset, size };
        DiskArea::from(parts)
    }

    #[test]
    fn a_label_in_the_second_sector_yields_its_identifier_and_its_areas()
    -> Result<(), volume_core_identifier::Error> {
        let scan = label_scan(1);

        let label = PhysicalVolumeLabel::try_from(scan.as_slice());

        let expectation = PhysicalVolumeLabel {
            identifier: Identifier::try_from(IDENTIFIER)?,
            device_size: DEVICE_SIZE,
            data_areas: vec![area(DATA_START, 0)],
            metadata_areas: vec![area(METADATA_START, METADATA_SIZE)],
        };
        assert_eq!(label, Ok(expectation));
        Ok(())
    }

    #[test]
    fn a_label_with_a_changed_byte_is_refused_by_its_checksum() {
        let mut scan = label_scan(1);
        scan[SECTOR_SIZE + 40] ^= 1;

        let label = PhysicalVolumeLabel::try_from(scan.as_slice());

        assert!(matches!(label, Err(Error::ChecksumMismatch { .. })));
    }

    #[test]
    fn four_sectors_without_a_label_are_refused() {
        let scan = vec![0u8; SCAN_SIZE];

        let label = PhysicalVolumeLabel::try_from(scan.as_slice());

        assert_eq!(label, Err(Error::LabelAbsence));
    }

    #[test]
    fn a_label_that_names_another_sector_is_refused() {
        let mut scan = label_scan(2);
        scan[2 * SECTOR_SIZE + 8] = 3;

        let label = PhysicalVolumeLabel::try_from(scan.as_slice());

        let error = Error::SectorMismatch {
            sector: 3,
            expectation: 2,
        };
        assert_eq!(label, Err(error));
    }

    #[test]
    fn a_label_of_another_type_is_refused() {
        let mut scan = label_scan(0);
        scan[24..32].copy_from_slice(b"LVM1 001");
        seal(&mut scan[..SECTOR_SIZE]);

        let label = PhysicalVolumeLabel::try_from(scan.as_slice());

        assert_eq!(label, Err(Error::TypeRefusal));
    }

    #[test]
    fn a_scan_shorter_than_four_sectors_is_refused() {
        let scan = vec![0u8; SECTOR_SIZE];

        let label = PhysicalVolumeLabel::try_from(scan.as_slice());

        assert!(matches!(label, Err(Error::Record { .. })));
    }
}

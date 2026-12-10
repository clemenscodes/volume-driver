pub mod parts;

use alloc::string::String;
use alloc::vec::Vec;

use parts::LinearVolumeParts;
use volume_core_identifier::identifier::Identifier;

use crate::Error;
use crate::mapping::Mapping;
use crate::mapping::parts::MappingParts;
use crate::physical_volume::PhysicalVolume;
use crate::run::Run;
use crate::run::parts::RunParts;
use crate::segment::Segment;
use crate::segment_layout::SegmentLayout;
use crate::stripe::Stripe;
use crate::volume_group::VolumeGroup;

const SECTOR_SIZE: u64 = 512;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LinearVolume {
    name: String,
    identifier: Identifier,
    runs: Vec<Run>,
    size: u64,
}

impl TryFrom<LinearVolumeParts<'_>> for LinearVolume {
    type Error = Error;

    fn try_from(parts: LinearVolumeParts<'_>) -> Result<Self, Self::Error> {
        let LinearVolumeParts {
            volume_group,
            logical_volume,
            physical_volume,
        } = parts;
        let name = String::from(logical_volume.name());
        let overflow = || Error::SizeOverflow {
            volume: name.clone(),
        };
        let extent_size = volume_group
            .extent_size()
            .checked_mul(SECTOR_SIZE)
            .ok_or_else(overflow)?;
        let data_start = physical_volume
            .data_start()
            .checked_mul(SECTOR_SIZE)
            .ok_or_else(overflow)?;
        let mut segments: Vec<&Segment> = logical_volume.segments().iter().collect();
        segments.sort_by_key(|segment| segment.start_extent());
        if segments.is_empty() {
            return Err(Error::SegmentAbsence { volume: name });
        }
        let mut runs = Vec::new();
        let mut extent = 0u64;
        for segment in segments {
            let stripe = Self::try_stripe(&name, volume_group, physical_volume, segment)?;
            if segment.start_extent() != extent {
                return Err(Error::SegmentGap {
                    volume: name,
                    extent,
                });
            }
            let extent_count = segment.extent_count();
            let disk_end = stripe
                .start_extent()
                .checked_add(extent_count)
                .ok_or_else(overflow)?;
            if disk_end > physical_volume.extent_count() {
                return Err(Error::ExtentExcess {
                    volume: name,
                    extent: disk_end,
                });
            }
            let volume_offset = extent.checked_mul(extent_size).ok_or_else(overflow)?;
            let disk_offset = stripe
                .start_extent()
                .checked_mul(extent_size)
                .and_then(|offset| offset.checked_add(data_start))
                .ok_or_else(overflow)?;
            let length = extent_count.checked_mul(extent_size).ok_or_else(overflow)?;
            let run_parts = RunParts {
                volume_offset,
                disk_offset,
                length,
            };
            runs.push(Run::from(run_parts));
            extent = extent.checked_add(extent_count).ok_or_else(overflow)?;
        }
        let size = extent.checked_mul(extent_size).ok_or_else(overflow)?;
        let identifier = *logical_volume.identifier();
        Ok(Self {
            name,
            identifier,
            runs,
            size,
        })
    }
}

impl LinearVolume {
    fn try_stripe<'group>(
        name: &str,
        volume_group: &VolumeGroup,
        physical_volume: &PhysicalVolume,
        segment: &'group Segment,
    ) -> Result<&'group Stripe, Error> {
        let volume = String::from(name);
        match segment.layout() {
            SegmentLayout::Linear { stripe } => {
                let stripe_volume = stripe.physical_volume_name();
                if stripe_volume == physical_volume.name() {
                    return Ok(stripe);
                }
                let physical_volume = String::from(stripe_volume);
                let presence = volume_group
                    .physical_volumes()
                    .iter()
                    .any(|candidate| candidate.name() == stripe_volume);
                if presence {
                    Err(Error::PhysicalVolumeSpread {
                        volume,
                        physical_volume,
                    })
                } else {
                    Err(Error::PhysicalVolumeAbsence {
                        volume,
                        physical_volume,
                    })
                }
            }
            SegmentLayout::Striped { stripe_count } => Err(Error::StripeCountRefusal {
                volume,
                stripe_count: *stripe_count,
            }),
            SegmentLayout::Foreign { segment_type } => Err(Error::SegmentTypeRefusal {
                volume,
                segment_type: segment_type.clone(),
            }),
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }

    #[must_use]
    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    #[must_use]
    pub fn maybe_mapping(&self, offset: u64) -> Option<Mapping> {
        let run = self.runs.iter().find(|run| {
            offset >= run.volume_offset() && offset - run.volume_offset() < run.length()
        })?;
        let skip = offset - run.volume_offset();
        let parts = MappingParts {
            disk_offset: run.disk_offset().checked_add(skip)?,
            length: run.length() - skip,
        };
        Some(Mapping::from(parts))
    }
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;

    use super::*;
    use crate::fixture;
    use crate::logical_volume::LogicalVolume;
    use crate::physical_volume::parts::PhysicalVolumeParts;

    type TestResult = Result<(), Box<dyn core::error::Error>>;

    const MEBIBYTE: u64 = 1_048_576;

    fn linear_volume(volume_group: &VolumeGroup, name: &str) -> Result<LinearVolume, Error> {
        let logical_volume = volume_group
            .logical_volumes()
            .iter()
            .find(|volume| volume.name() == name)
            .ok_or(Error::VolumeGroupAbsence)?;
        let physical_volume = volume_group
            .physical_volumes()
            .first()
            .ok_or(Error::VolumeGroupAbsence)?;
        let parts = LinearVolumeParts {
            volume_group,
            logical_volume,
            physical_volume,
        };
        LinearVolume::try_from(parts)
    }

    fn run(volume_offset: u64, disk_offset: u64, length: u64) -> Run {
        let parts = RunParts {
            volume_offset,
            disk_offset,
            length,
        };
        Run::from(parts)
    }

    fn mapping(disk_offset: u64, length: u64) -> Mapping {
        let parts = MappingParts {
            disk_offset,
            length,
        };
        Mapping::from(parts)
    }

    #[test]
    fn two_segments_in_reverse_order_on_the_disk_become_two_runs() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let volume = linear_volume(&volume_group, "boot")?;

        let runs = [
            run(0, 17 * MEBIBYTE, 20 * MEBIBYTE),
            run(20 * MEBIBYTE, MEBIBYTE, 16 * MEBIBYTE),
        ];
        assert_eq!(volume.runs(), runs.as_slice());
        assert_eq!(volume.size(), 36 * MEBIBYTE);
        Ok(())
    }

    #[test]
    fn an_offset_maps_to_the_disk_up_to_the_end_of_its_run() -> TestResult {
        let volume_group = fixture::volume_group()?;
        let volume = linear_volume(&volume_group, "boot")?;

        let mappings = [
            volume.maybe_mapping(512),
            volume.maybe_mapping(20 * MEBIBYTE + 4096),
            volume.maybe_mapping(36 * MEBIBYTE),
        ];

        let expectation = [
            Some(mapping(17 * MEBIBYTE + 512, 20 * MEBIBYTE - 512)),
            Some(mapping(MEBIBYTE + 4096, 16 * MEBIBYTE - 4096)),
            None,
        ];
        assert_eq!(mappings, expectation);
        Ok(())
    }

    #[test]
    fn a_segment_of_another_type_is_refused() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let volume = linear_volume(&volume_group, "mirror");

        let error = Error::SegmentTypeRefusal {
            volume: String::from("mirror"),
            segment_type: String::from("raid1"),
        };
        assert_eq!(volume, Err(error));
        Ok(())
    }

    #[test]
    fn a_segment_on_another_physical_volume_is_refused() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let volume = linear_volume(&volume_group, "spread");

        let error = Error::PhysicalVolumeSpread {
            volume: String::from("spread"),
            physical_volume: String::from("pv1"),
        };
        assert_eq!(volume, Err(error));
        Ok(())
    }

    #[test]
    fn a_segment_of_two_stripes_is_refused() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let volume = linear_volume(&volume_group, "striped");

        let error = Error::StripeCountRefusal {
            volume: String::from("striped"),
            stripe_count: 2,
        };
        assert_eq!(volume, Err(error));
        Ok(())
    }

    #[test]
    fn segments_with_a_gap_between_them_are_refused() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let volume = linear_volume(&volume_group, "gap");

        let error = Error::SegmentGap {
            volume: String::from("gap"),
            extent: 1,
        };
        assert_eq!(volume, Err(error));
        Ok(())
    }

    #[test]
    fn a_segment_beyond_its_physical_volume_is_refused() -> TestResult {
        let volume_group = fixture::volume_group()?;
        let boot = volume_group
            .logical_volumes()
            .first()
            .ok_or(Error::VolumeGroupAbsence)?;
        let first_volume = volume_group
            .physical_volumes()
            .first()
            .ok_or(Error::VolumeGroupAbsence)?;
        let volume_parts = PhysicalVolumeParts {
            name: String::from(first_volume.name()),
            identifier: *first_volume.identifier(),
            data_start: first_volume.data_start(),
            extent_count: 8,
        };
        let physical_volume = PhysicalVolume::from(volume_parts);
        let parts = LinearVolumeParts {
            volume_group: &volume_group,
            logical_volume: boot,
            physical_volume: &physical_volume,
        };

        let volume = LinearVolume::try_from(parts);

        let error = Error::ExtentExcess {
            volume: String::from("boot"),
            extent: 9,
        };
        assert_eq!(volume, Err(error));
        Ok(())
    }

    #[test]
    fn the_identifier_of_a_linear_volume_is_its_logical_volume() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let volume = linear_volume(&volume_group, "boot")?;

        let boot = volume_group.logical_volumes().first();
        assert_eq!(
            boot.map(LogicalVolume::identifier),
            Some(volume.identifier())
        );
        Ok(())
    }
}

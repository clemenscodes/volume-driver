use alloc::string::String;
use alloc::vec::Vec;

use volume_core_configuration::section::Section;
use volume_core_configuration::value::Value;
use volume_core_identifier::identifier::Identifier;

use crate::Error;
use crate::logical_volume::LogicalVolume;
use crate::logical_volume::parts::LogicalVolumeParts;
use crate::physical_volume::PhysicalVolume;
use crate::physical_volume::parts::PhysicalVolumeParts;
use crate::segment::Segment;
use crate::segment::parts::SegmentParts;
use crate::segment_layout::SegmentLayout;
use crate::stripe::Stripe;
use crate::stripe::parts::StripeParts;
use crate::visibility::Visibility;

const PHYSICAL_VOLUMES_SECTION: &str = "physical_volumes";
const LOGICAL_VOLUMES_SECTION: &str = "logical_volumes";
const SEGMENT_PREFIX: &str = "segment";
const VISIBILITY_STATUS: &str = "VISIBLE";
const STRIPED_TYPE: &str = "striped";
const LINEAR_STRIPE_COUNT: u64 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VolumeGroup {
    name: String,
    extent_size: u64,
    physical_volumes: Vec<PhysicalVolume>,
    logical_volumes: Vec<LogicalVolume>,
}

impl TryFrom<&Section> for VolumeGroup {
    type Error = Error;

    fn try_from(root: &Section) -> Result<Self, Self::Error> {
        let section = root.sections().next().ok_or(Error::VolumeGroupAbsence)?;
        let name = String::from(section.name());
        let extent_size = Self::try_count(section, "extent_size")?;
        let physical_volumes = section
            .maybe_section(PHYSICAL_VOLUMES_SECTION)
            .map_or_else(Vec::new, |volumes| volumes.sections().collect())
            .into_iter()
            .map(Self::try_physical_volume)
            .collect::<Result<Vec<PhysicalVolume>, Error>>()?;
        let logical_volumes = section
            .maybe_section(LOGICAL_VOLUMES_SECTION)
            .map_or_else(Vec::new, |volumes| volumes.sections().collect())
            .into_iter()
            .map(Self::try_logical_volume)
            .collect::<Result<Vec<LogicalVolume>, Error>>()?;
        Ok(Self {
            name,
            extent_size,
            physical_volumes,
            logical_volumes,
        })
    }
}

impl VolumeGroup {
    fn field_absence(section: &Section, field: &str) -> Error {
        Error::FieldAbsence {
            section: String::from(section.name()),
            field: String::from(field),
        }
    }

    fn field_refusal(section: &Section, field: &str) -> Error {
        Error::FieldRefusal {
            section: String::from(section.name()),
            field: String::from(field),
        }
    }

    fn try_value<'section>(
        section: &'section Section,
        field: &str,
    ) -> Result<&'section Value, Error> {
        section
            .maybe_value(field)
            .ok_or_else(|| Self::field_absence(section, field))
    }

    fn try_count(section: &Section, field: &str) -> Result<u64, Error> {
        let value = Self::try_value(section, field)?;
        let integer = value
            .maybe_integer()
            .ok_or_else(|| Self::field_refusal(section, field))?;
        u64::try_from(integer).map_err(|_| Self::field_refusal(section, field))
    }

    fn try_text<'section>(section: &'section Section, field: &str) -> Result<&'section str, Error> {
        let value = Self::try_value(section, field)?;
        value
            .maybe_text()
            .ok_or_else(|| Self::field_refusal(section, field))
    }

    fn try_identifier(section: &Section) -> Result<Identifier, Error> {
        let text = Self::try_text(section, "id")?;
        Identifier::try_from(text).map_err(|error| Error::Identifier {
            section: String::from(section.name()),
            error,
        })
    }

    fn try_physical_volume(section: &Section) -> Result<PhysicalVolume, Error> {
        let parts = PhysicalVolumeParts {
            name: String::from(section.name()),
            identifier: Self::try_identifier(section)?,
            data_start: Self::try_count(section, "pe_start")?,
            extent_count: Self::try_count(section, "pe_count")?,
        };
        Ok(PhysicalVolume::from(parts))
    }

    fn try_logical_volume(section: &Section) -> Result<LogicalVolume, Error> {
        let statuses = Self::try_value(section, "status")?
            .maybe_values()
            .ok_or_else(|| Self::field_refusal(section, "status"))?;
        let visibility_presence = statuses
            .iter()
            .any(|status| status.maybe_text() == Some(VISIBILITY_STATUS));
        let visibility = if visibility_presence {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let segments = section
            .sections()
            .filter(|segment| segment.name().starts_with(SEGMENT_PREFIX))
            .map(Self::try_segment)
            .collect::<Result<Vec<Segment>, Error>>()?;
        let parts = LogicalVolumeParts {
            name: String::from(section.name()),
            identifier: Self::try_identifier(section)?,
            visibility,
            segments,
        };
        Ok(LogicalVolume::from(parts))
    }

    fn try_segment(section: &Section) -> Result<Segment, Error> {
        let segment_type = Self::try_text(section, "type")?;
        let layout = if segment_type == STRIPED_TYPE {
            Self::try_striped_layout(section)?
        } else {
            let segment_type = String::from(segment_type);
            SegmentLayout::Foreign { segment_type }
        };
        let parts = SegmentParts {
            start_extent: Self::try_count(section, "start_extent")?,
            extent_count: Self::try_count(section, "extent_count")?,
            layout,
        };
        Ok(Segment::from(parts))
    }

    fn try_striped_layout(section: &Section) -> Result<SegmentLayout, Error> {
        let stripe_count = Self::try_count(section, "stripe_count")?;
        if stripe_count != LINEAR_STRIPE_COUNT {
            return Ok(SegmentLayout::Striped { stripe_count });
        }
        let refusal = || Self::field_refusal(section, "stripes");
        let stripes = Self::try_value(section, "stripes")?
            .maybe_values()
            .ok_or_else(refusal)?;
        let [name_value, extent_value] = stripes else {
            return Err(refusal());
        };
        let name = name_value.maybe_text().ok_or_else(refusal)?;
        let extent = extent_value.maybe_integer().ok_or_else(refusal)?;
        let parts = StripeParts {
            physical_volume_name: String::from(name),
            start_extent: u64::try_from(extent).map_err(|_| refusal())?,
        };
        let stripe = Stripe::from(parts);
        Ok(SegmentLayout::Linear { stripe })
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn extent_size(&self) -> u64 {
        self.extent_size
    }

    #[must_use]
    pub fn physical_volumes(&self) -> &[PhysicalVolume] {
        &self.physical_volumes
    }

    #[must_use]
    pub fn logical_volumes(&self) -> &[LogicalVolume] {
        &self.logical_volumes
    }

    #[must_use]
    pub fn maybe_physical_volume(&self, identifier: &Identifier) -> Option<&PhysicalVolume> {
        self.physical_volumes
            .iter()
            .find(|volume| volume.identifier() == identifier)
    }
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;
    use alloc::vec;

    use super::*;
    use crate::fixture;

    type TestResult = Result<(), Box<dyn core::error::Error>>;

    #[test]
    fn a_volume_group_yields_its_extent_size_and_its_physical_volumes() -> TestResult {
        let text = fixture::METADATA_TEXT;

        let root = Section::try_from(text)?;
        let volume_group = VolumeGroup::try_from(&root)?;

        let names: Vec<&str> = volume_group
            .physical_volumes()
            .iter()
            .map(PhysicalVolume::name)
            .collect();
        assert_eq!(volume_group.name(), "firmware");
        assert_eq!(volume_group.extent_size(), 8192);
        assert_eq!(names, vec!["pv0", "pv1"]);
        Ok(())
    }

    #[test]
    fn a_physical_volume_is_found_by_its_identifier() -> TestResult {
        let identifier = Identifier::try_from("Tg5hNs-2kWq-Pz8x-Lr4v-Cy6m-Bd3e-Fj7uHa")?;

        let volume_group = fixture::volume_group()?;

        let volume = volume_group.maybe_physical_volume(&identifier);
        assert_eq!(volume.map(PhysicalVolume::name), Some("pv1"));
        Ok(())
    }

    #[test]
    fn a_logical_volume_keeps_its_segments_and_its_visibility() -> TestResult {
        let volume_group = fixture::volume_group()?;

        let boot = volume_group.logical_volumes().first();
        let gap = volume_group.logical_volumes().last();

        let stripe_parts = StripeParts {
            physical_volume_name: String::from("pv0"),
            start_extent: 4,
        };
        let segment_parts = SegmentParts {
            start_extent: 0,
            extent_count: 5,
            layout: SegmentLayout::Linear {
                stripe: Stripe::from(stripe_parts),
            },
        };
        let first_segment = Segment::from(segment_parts);
        assert_eq!(
            boot.map(LogicalVolume::visibility),
            Some(Visibility::Visible)
        );
        assert_eq!(
            boot.and_then(|boot| boot.segments().first()),
            Some(&first_segment)
        );
        assert_eq!(gap.map(LogicalVolume::visibility), Some(Visibility::Hidden));
        Ok(())
    }

    #[test]
    fn a_segment_of_another_type_keeps_its_type() -> TestResult {
        let segment_type = String::from("raid1");

        let volume_group = fixture::volume_group()?;

        let mirror = volume_group
            .logical_volumes()
            .iter()
            .find(|volume| volume.name() == "mirror");
        let layout = mirror
            .and_then(|mirror| mirror.segments().first())
            .map(Segment::layout);
        assert_eq!(layout, Some(&SegmentLayout::Foreign { segment_type }));
        Ok(())
    }

    #[test]
    fn a_volume_group_without_its_extent_size_is_refused() -> TestResult {
        let root = Section::try_from("firmware {\nseqno = 1\n}\n")?;

        let volume_group = VolumeGroup::try_from(&root);

        let error = Error::FieldAbsence {
            section: String::from("firmware"),
            field: String::from("extent_size"),
        };
        assert_eq!(volume_group, Err(error));
        Ok(())
    }

    #[test]
    fn a_metadata_text_without_a_section_is_refused() -> TestResult {
        let root = Section::try_from("contents = \"Text Format Volume Group\"\n")?;

        let volume_group = VolumeGroup::try_from(&root);

        assert_eq!(volume_group, Err(Error::VolumeGroupAbsence));
        Ok(())
    }
}

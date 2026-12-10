use crate::logical_volume::LogicalVolume;
use crate::physical_volume::PhysicalVolume;
use crate::volume_group::VolumeGroup;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct LinearVolumeParts<'group> {
    pub volume_group: &'group VolumeGroup,
    pub logical_volume: &'group LogicalVolume,
    pub physical_volume: &'group PhysicalVolume,
}

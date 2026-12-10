use alloc::vec::Vec;

use volume_core_volume_group::linear_volume::LinearVolume;

use crate::refusal::Refusal;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InventoryParts {
    pub volumes: Vec<LinearVolume>,
    pub refusals: Vec<Refusal>,
}

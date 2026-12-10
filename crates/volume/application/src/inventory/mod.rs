pub mod parts;

use alloc::vec::Vec;

use parts::InventoryParts;
use volume_core_volume_group::linear_volume::LinearVolume;

use crate::refusal::Refusal;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Inventory {
    volumes: Vec<LinearVolume>,
    refusals: Vec<Refusal>,
}

impl From<InventoryParts> for Inventory {
    fn from(parts: InventoryParts) -> Self {
        let InventoryParts { volumes, refusals } = parts;
        Self { volumes, refusals }
    }
}

impl Inventory {
    #[must_use]
    pub fn volumes(&self) -> &[LinearVolume] {
        &self.volumes
    }

    #[must_use]
    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    #[must_use]
    pub fn into_volumes(self) -> Vec<LinearVolume> {
        self.volumes
    }
}

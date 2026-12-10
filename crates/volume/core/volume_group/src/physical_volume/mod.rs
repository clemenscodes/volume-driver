pub mod parts;

use alloc::string::String;

use parts::PhysicalVolumeParts;
use volume_core_identifier::identifier::Identifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PhysicalVolume {
    name: String,
    identifier: Identifier,
    data_start: u64,
    extent_count: u64,
}

impl From<PhysicalVolumeParts> for PhysicalVolume {
    fn from(parts: PhysicalVolumeParts) -> Self {
        let PhysicalVolumeParts {
            name,
            identifier,
            data_start,
            extent_count,
        } = parts;
        Self {
            name,
            identifier,
            data_start,
            extent_count,
        }
    }
}

impl PhysicalVolume {
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    #[must_use]
    pub fn data_start(&self) -> u64 {
        self.data_start
    }

    #[must_use]
    pub fn extent_count(&self) -> u64 {
        self.extent_count
    }
}

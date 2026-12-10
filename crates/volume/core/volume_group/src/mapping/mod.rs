pub mod parts;

use parts::MappingParts;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Mapping {
    disk_offset: u64,
    length: u64,
}

impl From<MappingParts> for Mapping {
    fn from(parts: MappingParts) -> Self {
        let MappingParts {
            disk_offset,
            length,
        } = parts;
        Self {
            disk_offset,
            length,
        }
    }
}

impl Mapping {
    #[must_use]
    pub fn disk_offset(&self) -> u64 {
        self.disk_offset
    }

    #[must_use]
    pub fn length(&self) -> u64 {
        self.length
    }
}

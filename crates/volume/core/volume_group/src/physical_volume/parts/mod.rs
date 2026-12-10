use alloc::string::String;

use volume_core_identifier::identifier::Identifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PhysicalVolumeParts {
    pub name: String,
    pub identifier: Identifier,
    pub data_start: u64,
    pub extent_count: u64,
}

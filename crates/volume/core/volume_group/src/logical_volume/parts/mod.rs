use alloc::string::String;
use alloc::vec::Vec;

use volume_core_identifier::identifier::Identifier;

use crate::segment::Segment;
use crate::visibility::Visibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicalVolumeParts {
    pub name: String,
    pub identifier: Identifier,
    pub visibility: Visibility,
    pub segments: Vec<Segment>,
}

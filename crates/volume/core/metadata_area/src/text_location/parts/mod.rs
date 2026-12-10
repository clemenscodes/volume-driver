use volume_core_checksum::checksum::Checksum;

use crate::usage::Usage;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct TextLocationParts {
    pub offset: u64,
    pub size: u64,
    pub checksum: Checksum,
    pub usage: Usage,
}

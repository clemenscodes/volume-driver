pub mod parts;

use parts::TextLocationParts;
use volume_core_checksum::checksum::Checksum;

use crate::usage::Usage;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct TextLocation {
    offset: u64,
    size: u64,
    checksum: Checksum,
    usage: Usage,
}

impl From<TextLocationParts> for TextLocation {
    fn from(parts: TextLocationParts) -> Self {
        let TextLocationParts {
            offset,
            size,
            checksum,
            usage,
        } = parts;
        Self {
            offset,
            size,
            checksum,
            usage,
        }
    }
}

impl TextLocation {
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }

    #[must_use]
    pub fn checksum(&self) -> Checksum {
        self.checksum
    }

    #[must_use]
    pub fn usage(&self) -> Usage {
        self.usage
    }
}

pub mod parts;

use alloc::string::String;
use alloc::vec::Vec;

use parts::LogicalVolumeParts;
use volume_core_identifier::identifier::Identifier;

use crate::segment::Segment;
use crate::visibility::Visibility;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicalVolume {
    name: String,
    identifier: Identifier,
    visibility: Visibility,
    segments: Vec<Segment>,
}

impl From<LogicalVolumeParts> for LogicalVolume {
    fn from(parts: LogicalVolumeParts) -> Self {
        let LogicalVolumeParts {
            name,
            identifier,
            visibility,
            segments,
        } = parts;
        Self {
            name,
            identifier,
            visibility,
            segments,
        }
    }
}

impl LogicalVolume {
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn identifier(&self) -> &Identifier {
        &self.identifier
    }

    #[must_use]
    pub fn visibility(&self) -> Visibility {
        self.visibility
    }

    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }
}

pub mod parts;

use parts::RunParts;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Run {
    volume_offset: u64,
    disk_offset: u64,
    length: u64,
}

impl From<RunParts> for Run {
    fn from(parts: RunParts) -> Self {
        let RunParts {
            volume_offset,
            disk_offset,
            length,
        } = parts;
        Self {
            volume_offset,
            disk_offset,
            length,
        }
    }
}

impl Run {
    #[must_use]
    pub fn volume_offset(&self) -> u64 {
        self.volume_offset
    }

    #[must_use]
    pub fn disk_offset(&self) -> u64 {
        self.disk_offset
    }

    #[must_use]
    pub fn length(&self) -> u64 {
        self.length
    }
}

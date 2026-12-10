pub mod parts;

use parts::DiskAreaParts;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DiskArea {
    offset: u64,
    size: u64,
}

impl From<DiskAreaParts> for DiskArea {
    fn from(parts: DiskAreaParts) -> Self {
        let DiskAreaParts { offset, size } = parts;
        Self { offset, size }
    }
}

impl DiskArea {
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }
}

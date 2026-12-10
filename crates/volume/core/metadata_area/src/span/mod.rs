pub mod parts;

use parts::SpanParts;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Span {
    offset: u64,
    length: u64,
}

impl From<SpanParts> for Span {
    fn from(parts: SpanParts) -> Self {
        let SpanParts { offset, length } = parts;
        Self { offset, length }
    }
}

impl Span {
    #[must_use]
    pub fn offset(&self) -> u64 {
        self.offset
    }

    #[must_use]
    pub fn length(&self) -> u64 {
        self.length
    }
}

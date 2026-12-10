#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SpanParts {
    pub offset: u64,
    pub length: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DiskAreaParts {
    pub offset: u64,
    pub size: u64,
}

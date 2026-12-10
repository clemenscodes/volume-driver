#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BlockGeometryParts {
    pub block_size: u32,
    pub volume_size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct MappingParts {
    pub disk_offset: u64,
    pub length: u64,
}

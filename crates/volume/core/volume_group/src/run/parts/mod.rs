#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RunParts {
    pub volume_offset: u64,
    pub disk_offset: u64,
    pub length: u64,
}

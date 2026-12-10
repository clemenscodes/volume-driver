use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StripeParts {
    pub physical_volume_name: String,
    pub start_extent: u64,
}

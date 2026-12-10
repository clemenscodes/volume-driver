use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RefusalParts {
    pub name: String,
    pub error: volume_core_volume_group::Error,
}

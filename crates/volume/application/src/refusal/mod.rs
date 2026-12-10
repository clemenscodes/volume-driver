pub mod parts;

use alloc::string::String;
use core::fmt;

use parts::RefusalParts;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Refusal {
    name: String,
    error: volume_core_volume_group::Error,
}

impl From<RefusalParts> for Refusal {
    fn from(parts: RefusalParts) -> Self {
        let RefusalParts { name, error } = parts;
        Self { name, error }
    }
}

impl Refusal {
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn error(&self) -> &volume_core_volume_group::Error {
        &self.error
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "logical volume {} refused: {}",
            self.name, self.error
        )
    }
}

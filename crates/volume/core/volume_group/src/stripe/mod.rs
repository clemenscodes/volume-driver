pub mod parts;

use alloc::string::String;

use parts::StripeParts;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Stripe {
    physical_volume_name: String,
    start_extent: u64,
}

impl From<StripeParts> for Stripe {
    fn from(parts: StripeParts) -> Self {
        let StripeParts {
            physical_volume_name,
            start_extent,
        } = parts;
        Self {
            physical_volume_name,
            start_extent,
        }
    }
}

impl Stripe {
    #[must_use]
    pub fn physical_volume_name(&self) -> &str {
        &self.physical_volume_name
    }

    #[must_use]
    pub fn start_extent(&self) -> u64 {
        self.start_extent
    }
}

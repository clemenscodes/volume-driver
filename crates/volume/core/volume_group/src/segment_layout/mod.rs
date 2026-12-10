use alloc::string::String;

use crate::stripe::Stripe;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SegmentLayout {
    Linear { stripe: Stripe },
    Striped { stripe_count: u64 },
    Foreign { segment_type: String },
}

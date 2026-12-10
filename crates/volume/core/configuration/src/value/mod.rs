use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Value {
    Integer { integer: i64 },
    Decimal { text: String },
    Text { text: String },
    List { values: Vec<Value> },
}

impl Value {
    #[must_use]
    pub fn maybe_integer(&self) -> Option<i64> {
        match self {
            Self::Integer { integer } => Some(*integer),
            Self::Decimal { .. } | Self::Text { .. } | Self::List { .. } => None,
        }
    }

    #[must_use]
    pub fn maybe_text(&self) -> Option<&str> {
        match self {
            Self::Text { text } => Some(text.as_str()),
            Self::Integer { .. } | Self::Decimal { .. } | Self::List { .. } => None,
        }
    }

    #[must_use]
    pub fn maybe_values(&self) -> Option<&[Value]> {
        match self {
            Self::List { values } => Some(values.as_slice()),
            Self::Integer { .. } | Self::Decimal { .. } | Self::Text { .. } => None,
        }
    }
}

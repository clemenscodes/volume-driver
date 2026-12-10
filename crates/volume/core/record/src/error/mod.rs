use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    Truncation {
        offset: usize,
        length: usize,
        size: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncation {
                offset,
                length,
                size,
            } => write!(
                formatter,
                "field of {length} bytes from {offset} beyond a record of {size} bytes"
            ),
        }
    }
}

impl core::error::Error for Error {}

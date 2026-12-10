use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    LengthMismatch { length: usize, expectation: usize },
    CharacterRefusal { character: u8 },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                length,
                expectation,
            } => write!(
                formatter,
                "identifier of {length} characters, expected {expectation}"
            ),
            Self::CharacterRefusal { character } => {
                write!(formatter, "identifier with the byte {character:#04x}")
            }
        }
    }
}

impl core::error::Error for Error {}

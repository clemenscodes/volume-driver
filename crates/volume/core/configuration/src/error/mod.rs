use alloc::string::String;
use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    CharacterRefusal { offset: usize, character: u8 },
    TextUnterminated { offset: usize },
    TextEncoding { offset: usize },
    TokenRefusal { offset: usize },
    ValueRefusal { offset: usize },
    TextEnd,
    BraceExcess { offset: usize },
    SectionUnclosed { name: String },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CharacterRefusal { offset, character } => write!(
                formatter,
                "metadata text: byte {character:#04x} at the offset {offset}"
            ),
            Self::TextUnterminated { offset } => write!(
                formatter,
                "metadata text: string from the offset {offset} without its end"
            ),
            Self::TextEncoding { offset } => write!(
                formatter,
                "metadata text: string from the offset {offset} not in UTF-8"
            ),
            Self::TokenRefusal { offset } => {
                write!(
                    formatter,
                    "metadata text: unexpected token at the offset {offset}"
                )
            }
            Self::ValueRefusal { offset } => {
                write!(formatter, "metadata text: no value at the offset {offset}")
            }
            Self::TextEnd => formatter.write_str("metadata text: end inside an assignment"),
            Self::BraceExcess { offset } => {
                write!(
                    formatter,
                    "metadata text: closing brace at the offset {offset} without a section"
                )
            }
            Self::SectionUnclosed { name } => {
                write!(
                    formatter,
                    "metadata text: section {name} without its closing brace"
                )
            }
        }
    }
}

impl core::error::Error for Error {}

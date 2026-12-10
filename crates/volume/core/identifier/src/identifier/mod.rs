use core::fmt;

use crate::Error;

const CHARACTER_COUNT: usize = 32;
const SEPARATOR: u8 = b'-';
const SEPARATOR_POSITIONS: [usize; 6] = [6, 10, 14, 18, 22, 26];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Identifier {
    characters: [u8; CHARACTER_COUNT],
}

impl TryFrom<&[u8]> for Identifier {
    type Error = Error;

    fn try_from(text: &[u8]) -> Result<Self, Self::Error> {
        let mut characters = [0u8; CHARACTER_COUNT];
        let mut length = 0usize;
        for byte in text.iter().copied().filter(|byte| *byte != SEPARATOR) {
            if !byte.is_ascii_graphic() {
                return Err(Error::CharacterRefusal { character: byte });
            }
            if let Some(slot) = characters.get_mut(length) {
                *slot = byte;
            }
            length += 1;
        }
        if length != CHARACTER_COUNT {
            let expectation = CHARACTER_COUNT;
            return Err(Error::LengthMismatch {
                length,
                expectation,
            });
        }
        Ok(Self { characters })
    }
}

impl TryFrom<&str> for Identifier {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let bytes = text.as_bytes();
        Self::try_from(bytes)
    }
}

impl Identifier {
    #[must_use]
    pub fn characters(&self) -> &[u8; CHARACTER_COUNT] {
        &self.characters
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for position in 0..CHARACTER_COUNT {
            if SEPARATOR_POSITIONS.contains(&position) {
                formatter.write_str("-")?;
            }
            if let Some(character) = self.characters.get(position) {
                write!(formatter, "{}", char::from(*character))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use super::*;

    #[test]
    fn the_text_of_the_metadata_and_the_bytes_of_the_label_name_the_same_identifier() {
        let text = "Lw4vPh-m1d0-xN3d-GkTq-7yZ2-cRb8-sAe5Fu";
        let bytes = b"Lw4vPhm1d0xN3dGkTq7yZ2cRb8sAe5Fu".as_slice();

        let identifiers = [Identifier::try_from(text), Identifier::try_from(bytes)];

        assert_eq!(identifiers[0], identifiers[1]);
    }

    #[test]
    fn an_identifier_reads_with_its_separators() {
        let bytes = b"Lw4vPhm1d0xN3dGkTq7yZ2cRb8sAe5Fu".as_slice();

        let text = Identifier::try_from(bytes).map(|identifier| format!("{identifier}"));

        assert_eq!(
            text.as_deref(),
            Ok("Lw4vPh-m1d0-xN3d-GkTq-7yZ2-cRb8-sAe5Fu")
        );
    }

    #[test]
    fn an_identifier_of_31_characters_is_refused() {
        let text = "Lw4vPh-m1d0-xN3d-GkTq-7yZ2-cRb8-sAe5F";

        let identifier = Identifier::try_from(text);

        let error = Error::LengthMismatch {
            length: 31,
            expectation: 32,
        };
        assert_eq!(identifier, Err(error));
    }

    #[test]
    fn an_identifier_with_a_zero_byte_is_refused() {
        let bytes = [0u8; 32];

        let identifier = Identifier::try_from(bytes.as_slice());

        assert_eq!(identifier, Err(Error::CharacterRefusal { character: 0 }));
    }
}

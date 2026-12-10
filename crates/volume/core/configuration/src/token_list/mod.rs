use alloc::string::String;
use alloc::vec::Vec;

use crate::Error;
use crate::token::Token;
use crate::token::parts::TokenParts;
use crate::token_kind::TokenKind;

const COMMENT_MARK: u8 = b'#';
const LINE_END: u8 = b'\n';
const QUOTATION_MARK: u8 = b'"';
const ESCAPE_MARK: u8 = b'\\';
const WORD_PUNCTUATION: &[u8] = b"_.+-";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TokenList {
    tokens: Vec<Token>,
}

impl TryFrom<&str> for TokenList {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let bytes = text.as_bytes();
        let mut tokens = Vec::new();
        let mut position = 0usize;
        while let Some(byte) = bytes.get(position).copied() {
            let offset = position;
            let maybe_kind = match byte {
                b' ' | b'\t' | b'\r' | LINE_END => None,
                COMMENT_MARK => {
                    position = Self::comment_end(bytes, position);
                    None
                }
                b'{' => Some(TokenKind::OpeningBrace),
                b'}' => Some(TokenKind::ClosingBrace),
                b'[' => Some(TokenKind::OpeningBracket),
                b']' => Some(TokenKind::ClosingBracket),
                b'=' => Some(TokenKind::Equality),
                b',' => Some(TokenKind::Comma),
                QUOTATION_MARK => {
                    let text = Self::try_text(bytes, &mut position)?;
                    Some(TokenKind::Text { text })
                }
                _ if Self::word_presence(byte) => {
                    let word = Self::try_word(bytes, &mut position)?;
                    Some(TokenKind::Word { word })
                }
                _ => {
                    return Err(Error::CharacterRefusal {
                        offset,
                        character: byte,
                    });
                }
            };
            if let Some(kind) = maybe_kind {
                let parts = TokenParts { kind, offset };
                tokens.push(Token::from(parts));
            }
            position += 1;
        }
        Ok(Self { tokens })
    }
}

impl TokenList {
    fn word_presence(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || WORD_PUNCTUATION.contains(&byte)
    }

    fn comment_end(bytes: &[u8], start: usize) -> usize {
        let mut position = start;
        while bytes
            .get(position + 1)
            .is_some_and(|byte| *byte != LINE_END)
        {
            position += 1;
        }
        position
    }

    fn try_word(bytes: &[u8], position: &mut usize) -> Result<String, Error> {
        let start = *position;
        while bytes
            .get(*position + 1)
            .is_some_and(|byte| Self::word_presence(*byte))
        {
            *position += 1;
        }
        let word_bytes = bytes
            .get(start..=*position)
            .ok_or(Error::TokenRefusal { offset: start })?;
        Self::try_string(word_bytes, start)
    }

    fn try_text(bytes: &[u8], position: &mut usize) -> Result<String, Error> {
        let start = *position;
        let mut text_bytes = Vec::new();
        loop {
            *position += 1;
            let byte = bytes
                .get(*position)
                .copied()
                .ok_or(Error::TextUnterminated { offset: start })?;
            match byte {
                QUOTATION_MARK => return Self::try_string(&text_bytes, start),
                ESCAPE_MARK => {
                    *position += 1;
                    let escaped = bytes
                        .get(*position)
                        .copied()
                        .ok_or(Error::TextUnterminated { offset: start })?;
                    text_bytes.push(escaped);
                }
                _ => text_bytes.push(byte),
            }
        }
    }

    fn try_string(bytes: &[u8], offset: usize) -> Result<String, Error> {
        let text = core::str::from_utf8(bytes).map_err(|_| Error::TextEncoding { offset })?;
        Ok(String::from(text))
    }

    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }
}

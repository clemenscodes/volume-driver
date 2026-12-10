pub mod parts;

use parts::TokenParts;

use crate::token_kind::TokenKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Token {
    kind: TokenKind,
    offset: usize,
}

impl From<TokenParts> for Token {
    fn from(parts: TokenParts) -> Self {
        let TokenParts { kind, offset } = parts;
        Self { kind, offset }
    }
}

impl Token {
    pub fn kind(&self) -> &TokenKind {
        &self.kind
    }

    pub fn offset(&self) -> usize {
        self.offset
    }
}

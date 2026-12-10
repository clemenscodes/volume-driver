use crate::token_kind::TokenKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TokenParts {
    pub kind: TokenKind,
    pub offset: usize,
}

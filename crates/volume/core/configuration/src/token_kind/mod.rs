use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TokenKind {
    Word { word: String },
    Text { text: String },
    OpeningBrace,
    ClosingBrace,
    OpeningBracket,
    ClosingBracket,
    Equality,
    Comma,
}

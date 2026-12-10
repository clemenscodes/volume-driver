use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::entry::Entry;
use crate::token::Token;
use crate::token_kind::TokenKind;
use crate::token_list::TokenList;
use crate::value::Value;

const DECIMAL_MARK: char = '.';
const NEGATIVE_MARK: char = '-';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Section {
    name: String,
    entries: Vec<Entry>,
}

impl TryFrom<&str> for Section {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let token_list = TokenList::try_from(text)?;
        let tokens = token_list.tokens();
        let root = Self {
            name: String::new(),
            entries: Vec::new(),
        };
        let mut stack = vec![root];
        let mut position = 0usize;
        while let Some(token) = tokens.get(position) {
            match token.kind() {
                TokenKind::Word { word } => {
                    let following = tokens.get(position + 1).ok_or(Error::TextEnd)?;
                    position += 2;
                    match following.kind() {
                        TokenKind::OpeningBrace => {
                            let section = Self {
                                name: word.clone(),
                                entries: Vec::new(),
                            };
                            stack.push(section);
                        }
                        TokenKind::Equality => {
                            let value = Self::try_value(tokens, &mut position)?;
                            let key = word.clone();
                            let entry = Entry::Assignment { key, value };
                            Self::append(&mut stack, entry);
                        }
                        TokenKind::Word { .. }
                        | TokenKind::Text { .. }
                        | TokenKind::ClosingBrace
                        | TokenKind::OpeningBracket
                        | TokenKind::ClosingBracket
                        | TokenKind::Comma => {
                            let offset = following.offset();
                            return Err(Error::TokenRefusal { offset });
                        }
                    }
                }
                TokenKind::ClosingBrace => {
                    let offset = token.offset();
                    if stack.len() < 2 {
                        return Err(Error::BraceExcess { offset });
                    }
                    let section = stack.pop().ok_or(Error::BraceExcess { offset })?;
                    let entry = Entry::Section { section };
                    Self::append(&mut stack, entry);
                    position += 1;
                }
                TokenKind::Text { .. }
                | TokenKind::OpeningBrace
                | TokenKind::OpeningBracket
                | TokenKind::ClosingBracket
                | TokenKind::Equality
                | TokenKind::Comma => {
                    let offset = token.offset();
                    return Err(Error::TokenRefusal { offset });
                }
            }
        }
        let top = stack.pop().ok_or(Error::TextEnd)?;
        if stack.is_empty() {
            Ok(top)
        } else {
            let name = top.name;
            Err(Error::SectionUnclosed { name })
        }
    }
}

impl Section {
    fn append(stack: &mut [Self], entry: Entry) {
        if let Some(section) = stack.last_mut() {
            section.entries.push(entry);
        }
    }

    fn try_value(tokens: &[Token], position: &mut usize) -> Result<Value, Error> {
        let token = tokens.get(*position).ok_or(Error::TextEnd)?;
        *position += 1;
        match token.kind() {
            TokenKind::OpeningBracket => Self::try_list(tokens, position),
            TokenKind::Word { .. }
            | TokenKind::Text { .. }
            | TokenKind::OpeningBrace
            | TokenKind::ClosingBrace
            | TokenKind::ClosingBracket
            | TokenKind::Equality
            | TokenKind::Comma => Self::try_scalar(token),
        }
    }

    fn try_list(tokens: &[Token], position: &mut usize) -> Result<Value, Error> {
        let mut values = Vec::new();
        loop {
            let token = tokens.get(*position).ok_or(Error::TextEnd)?;
            *position += 1;
            match token.kind() {
                TokenKind::ClosingBracket => return Ok(Value::List { values }),
                TokenKind::Comma => {}
                TokenKind::Word { .. }
                | TokenKind::Text { .. }
                | TokenKind::OpeningBrace
                | TokenKind::ClosingBrace
                | TokenKind::OpeningBracket
                | TokenKind::Equality => {
                    let value = Self::try_scalar(token)?;
                    values.push(value);
                }
            }
        }
    }

    fn try_scalar(token: &Token) -> Result<Value, Error> {
        let offset = token.offset();
        match token.kind() {
            TokenKind::Text { text } => {
                let text = text.clone();
                Ok(Value::Text { text })
            }
            TokenKind::Word { word } => Self::try_number(word, offset),
            TokenKind::OpeningBrace
            | TokenKind::ClosingBrace
            | TokenKind::OpeningBracket
            | TokenKind::ClosingBracket
            | TokenKind::Equality
            | TokenKind::Comma => Err(Error::ValueRefusal { offset }),
        }
    }

    fn try_number(word: &str, offset: usize) -> Result<Value, Error> {
        if let Ok(integer) = word.parse::<i64>() {
            return Ok(Value::Integer { integer });
        }
        let magnitude = word.strip_prefix(NEGATIVE_MARK).unwrap_or(word);
        let digit_presence = magnitude
            .split(DECIMAL_MARK)
            .all(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()));
        let mark_count = magnitude.matches(DECIMAL_MARK).count();
        if digit_presence && mark_count == 1 {
            let text = String::from(word);
            Ok(Value::Decimal { text })
        } else {
            Err(Error::ValueRefusal { offset })
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    #[must_use]
    pub fn maybe_value(&self, name: &str) -> Option<&Value> {
        self.entries.iter().find_map(|entry| match entry {
            Entry::Assignment { key, value } if key == name => Some(value),
            Entry::Assignment { .. } | Entry::Section { .. } => None,
        })
    }

    #[must_use]
    pub fn maybe_section(&self, name: &str) -> Option<&Section> {
        self.sections().find(|section| section.name == name)
    }

    pub fn sections(&self) -> impl Iterator<Item = &Section> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Section { section } => Some(section),
            Entry::Assignment { .. } => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const METADATA_TEXT: &str = "firmware {\n\
        id = \"Qm2Xc7-Lp4R\"\n\
        extent_size = 8192\n\
        status = [\"READ\", \"WRITE\"]\n\
        flags = []\n\
        logical_volumes {\n\
        boot {\n\
        stripes = [\n\"pv0\", 4\n]\n\
        }\n\
        }\n\
        }\n\
        # Generated by LVM2\n\
        contents = \"Text \\\"Format\\\"\"\t# a comment\n\
        ratio = -0.5\n";

    fn text(text: &str) -> Value {
        let text = String::from(text);
        Value::Text { text }
    }

    fn integer(integer: i64) -> Value {
        Value::Integer { integer }
    }

    #[test]
    fn the_sections_and_assignments_of_a_metadata_text_nest() -> Result<(), Error> {
        let source = METADATA_TEXT;

        let root = Section::try_from(source)?;

        let group = root.maybe_section("firmware");
        let boot = group
            .and_then(|group| group.maybe_section("logical_volumes"))
            .and_then(|volumes| volumes.maybe_section("boot"));
        let stripes = boot.and_then(|boot| boot.maybe_value("stripes"));
        let expectation = Value::List {
            values: vec![text("pv0"), integer(4)],
        };
        assert_eq!(stripes, Some(&expectation));
        Ok(())
    }

    #[test]
    fn scalars_read_as_integers_texts_and_decimals() -> Result<(), Error> {
        let source = METADATA_TEXT;

        let root = Section::try_from(source)?;

        let group = root.maybe_section("firmware");
        let extent_size = group.and_then(|group| group.maybe_value("extent_size"));
        let flags = group.and_then(|group| group.maybe_value("flags"));
        let contents = root.maybe_value("contents");
        let ratio = root.maybe_value("ratio");
        let decimal = Value::Decimal {
            text: String::from("-0.5"),
        };
        let empty_list = Value::List { values: Vec::new() };
        assert_eq!(extent_size, Some(&integer(8192)));
        assert_eq!(flags, Some(&empty_list));
        assert_eq!(contents, Some(&text("Text \"Format\"")));
        assert_eq!(ratio, Some(&decimal));
        Ok(())
    }

    #[test]
    fn a_section_without_its_closing_brace_is_refused() {
        let source = "firmware {\nseqno = 1\n";

        let root = Section::try_from(source);

        let name = String::from("firmware");
        assert_eq!(root, Err(Error::SectionUnclosed { name }));
    }

    #[test]
    fn a_closing_brace_without_a_section_is_refused() {
        let source = "seqno = 1\n}\n";

        let root = Section::try_from(source);

        assert_eq!(root, Err(Error::BraceExcess { offset: 10 }));
    }

    #[test]
    fn a_string_without_its_end_is_refused() {
        let source = "id = \"Qm2Xc7";

        let root = Section::try_from(source);

        assert_eq!(root, Err(Error::TextUnterminated { offset: 5 }));
    }

    #[test]
    fn a_character_outside_the_format_is_refused() {
        let source = "id = ;";

        let root = Section::try_from(source);

        let error = Error::CharacterRefusal {
            offset: 5,
            character: b';',
        };
        assert_eq!(root, Err(error));
    }

    #[test]
    fn a_word_that_is_no_number_is_no_value() {
        let source = "seqno = seven";

        let root = Section::try_from(source);

        assert_eq!(root, Err(Error::ValueRefusal { offset: 8 }));
    }

    #[test]
    fn an_assignment_without_its_value_is_refused() {
        let source = "seqno =";

        let root = Section::try_from(source);

        assert_eq!(root, Err(Error::TextEnd));
    }
}

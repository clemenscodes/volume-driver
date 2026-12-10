use alloc::string::String;

use crate::section::Section;
use crate::value::Value;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Entry {
    Assignment { key: String, value: Value },
    Section { section: Section },
}

use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DiskError {
    code: usize,
}

impl From<usize> for DiskError {
    fn from(code: usize) -> Self {
        Self { code }
    }
}

impl DiskError {
    #[must_use]
    pub fn code(&self) -> usize {
        self.code
    }
}

impl fmt::Display for DiskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "disk error {:#x}", self.code)
    }
}

impl core::error::Error for DiskError {}

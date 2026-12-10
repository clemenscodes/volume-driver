use core::fmt;

use volume_core_checksum::checksum::Checksum;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    Record {
        error: volume_core_record::Error,
    },
    ChecksumMismatch {
        stored: Checksum,
        computed: Checksum,
    },
    MagicMismatch,
    VersionRefusal {
        version: u32,
    },
    AreaSizeRefusal {
        size: u64,
    },
    TextLocationRefusal {
        offset: u64,
        size: u64,
        area_size: u64,
    },
}

impl From<volume_core_record::Error> for Error {
    fn from(error: volume_core_record::Error) -> Self {
        Self::Record { error }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Record { error } => write!(formatter, "metadata area header: {error}"),
            Self::ChecksumMismatch { stored, computed } => write!(
                formatter,
                "metadata area header with the checksum {stored}, computed {computed}"
            ),
            Self::MagicMismatch => formatter.write_str("metadata area header without its magic"),
            Self::VersionRefusal { version } => {
                write!(formatter, "metadata area header of the version {version}")
            }
            Self::AreaSizeRefusal { size } => {
                write!(formatter, "metadata area of {size} bytes")
            }
            Self::TextLocationRefusal {
                offset,
                size,
                area_size,
            } => write!(
                formatter,
                "metadata text of {size} bytes from {offset} outside an area of {area_size} bytes"
            ),
        }
    }
}

impl core::error::Error for Error {}

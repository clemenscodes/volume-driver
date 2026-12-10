use core::fmt;

use volume_core_checksum::checksum::Checksum;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    LabelAbsence,
    Record {
        error: volume_core_record::Error,
    },
    SectorMismatch {
        sector: u64,
        expectation: u64,
    },
    ChecksumMismatch {
        stored: Checksum,
        computed: Checksum,
    },
    TypeRefusal,
    HeaderOffsetRefusal {
        offset: u32,
    },
    Identifier {
        error: volume_core_identifier::Error,
    },
}

impl From<volume_core_record::Error> for Error {
    fn from(error: volume_core_record::Error) -> Self {
        Self::Record { error }
    }
}

impl From<volume_core_identifier::Error> for Error {
    fn from(error: volume_core_identifier::Error) -> Self {
        Self::Identifier { error }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LabelAbsence => formatter.write_str("no label LABELONE in the sectors 0 to 3"),
            Self::Record { error } => write!(formatter, "label: {error}"),
            Self::SectorMismatch {
                sector,
                expectation,
            } => write!(
                formatter,
                "label in the sector {expectation} names the sector {sector}"
            ),
            Self::ChecksumMismatch { stored, computed } => write!(
                formatter,
                "label with the checksum {stored}, computed {computed}"
            ),
            Self::TypeRefusal => formatter.write_str("label of a type other than LVM2 001"),
            Self::HeaderOffsetRefusal { offset } => {
                write!(formatter, "label with its header at the byte {offset}")
            }
            Self::Identifier { error } => write!(formatter, "label: {error}"),
        }
    }
}

impl core::error::Error for Error {}

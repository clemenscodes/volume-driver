use core::fmt;

use volume_core_checksum::checksum::Checksum;
use volume_core_identifier::identifier::Identifier;

use crate::disk_error::DiskError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    DiskRead {
        offset: u64,
        length: usize,
        error: DiskError,
    },
    Label {
        error: volume_core_label::Error,
    },
    MetadataArea {
        error: volume_core_metadata_area::Error,
    },
    MetadataAreaAbsence,
    TextChecksumMismatch {
        stored: Checksum,
        computed: Checksum,
    },
    TextSizeExcess {
        size: u64,
    },
    TextEncoding,
    Configuration {
        error: volume_core_configuration::Error,
    },
    VolumeGroup {
        error: volume_core_volume_group::Error,
    },
    PhysicalVolumeAbsence {
        identifier: Identifier,
    },
    VolumeRangeExcess {
        offset: u64,
        length: usize,
        size: u64,
    },
    BlockSizeRefusal {
        block_size: u32,
        volume_size: u64,
    },
    BufferSizeRefusal {
        buffer_size: usize,
        block_size: u32,
    },
    BlockRangeExcess {
        block: u64,
        buffer_size: usize,
        last_block: u64,
    },
}

impl From<volume_core_label::Error> for Error {
    fn from(error: volume_core_label::Error) -> Self {
        Self::Label { error }
    }
}

impl From<volume_core_metadata_area::Error> for Error {
    fn from(error: volume_core_metadata_area::Error) -> Self {
        Self::MetadataArea { error }
    }
}

impl From<volume_core_configuration::Error> for Error {
    fn from(error: volume_core_configuration::Error) -> Self {
        Self::Configuration { error }
    }
}

impl From<volume_core_volume_group::Error> for Error {
    fn from(error: volume_core_volume_group::Error) -> Self {
        Self::VolumeGroup { error }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DiskRead {
                offset,
                length,
                error,
            } => write!(
                formatter,
                "read of {length} bytes from the byte {offset}: {error}"
            ),
            Self::Label { error } => write!(formatter, "{error}"),
            Self::MetadataArea { error } => write!(formatter, "{error}"),
            Self::MetadataAreaAbsence => formatter.write_str("no metadata area with a text"),
            Self::TextChecksumMismatch { stored, computed } => write!(
                formatter,
                "metadata text with the checksum {stored}, computed {computed}"
            ),
            Self::TextSizeExcess { size } => {
                write!(formatter, "metadata text of {size} bytes")
            }
            Self::TextEncoding => formatter.write_str("metadata text not in UTF-8"),
            Self::Configuration { error } => write!(formatter, "{error}"),
            Self::VolumeGroup { error } => write!(formatter, "{error}"),
            Self::PhysicalVolumeAbsence { identifier } => write!(
                formatter,
                "volume group without the physical volume {identifier}"
            ),
            Self::VolumeRangeExcess {
                offset,
                length,
                size,
            } => write!(
                formatter,
                "read of {length} bytes from the byte {offset} beyond a volume of {size} bytes"
            ),
            Self::BlockSizeRefusal {
                block_size,
                volume_size,
            } => write!(
                formatter,
                "blocks of {block_size} bytes on a volume of {volume_size} bytes"
            ),
            Self::BufferSizeRefusal {
                buffer_size,
                block_size,
            } => write!(
                formatter,
                "buffer of {buffer_size} bytes for blocks of {block_size} bytes"
            ),
            Self::BlockRangeExcess {
                block,
                buffer_size,
                last_block,
            } => write!(
                formatter,
                "read of {buffer_size} bytes from the block {block} beyond the block {last_block}"
            ),
        }
    }
}

impl core::error::Error for Error {}

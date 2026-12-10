use alloc::string::String;
use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Error {
    VolumeGroupAbsence,
    FieldAbsence {
        section: String,
        field: String,
    },
    FieldRefusal {
        section: String,
        field: String,
    },
    Identifier {
        section: String,
        error: volume_core_identifier::Error,
    },
    SegmentAbsence {
        volume: String,
    },
    SegmentTypeRefusal {
        volume: String,
        segment_type: String,
    },
    StripeCountRefusal {
        volume: String,
        stripe_count: u64,
    },
    PhysicalVolumeSpread {
        volume: String,
        physical_volume: String,
    },
    PhysicalVolumeAbsence {
        volume: String,
        physical_volume: String,
    },
    SegmentGap {
        volume: String,
        extent: u64,
    },
    ExtentExcess {
        volume: String,
        extent: u64,
    },
    SizeOverflow {
        volume: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VolumeGroupAbsence => formatter.write_str("metadata without a volume group"),
            Self::FieldAbsence { section, field } => {
                write!(formatter, "{section}: no {field}")
            }
            Self::FieldRefusal { section, field } => {
                write!(formatter, "{section}: {field} of the wrong kind")
            }
            Self::Identifier { section, error } => write!(formatter, "{section}: {error}"),
            Self::SegmentAbsence { volume } => write!(formatter, "{volume}: no segment"),
            Self::SegmentTypeRefusal {
                volume,
                segment_type,
            } => write!(formatter, "{volume}: segment of the type {segment_type}"),
            Self::StripeCountRefusal {
                volume,
                stripe_count,
            } => write!(formatter, "{volume}: segment of {stripe_count} stripes"),
            Self::PhysicalVolumeSpread {
                volume,
                physical_volume,
            } => write!(
                formatter,
                "{volume}: segment on the other physical volume {physical_volume}"
            ),
            Self::PhysicalVolumeAbsence {
                volume,
                physical_volume,
            } => write!(
                formatter,
                "{volume}: segment on the unknown physical volume {physical_volume}"
            ),
            Self::SegmentGap { volume, extent } => {
                write!(formatter, "{volume}: no segment from the extent {extent}")
            }
            Self::ExtentExcess { volume, extent } => write!(
                formatter,
                "{volume}: segment up to the extent {extent} beyond its physical volume"
            ),
            Self::SizeOverflow { volume } => write!(formatter, "{volume}: size beyond 64 bits"),
        }
    }
}

impl core::error::Error for Error {}

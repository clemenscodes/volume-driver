use alloc::vec;
use alloc::vec::Vec;

use volume_core_checksum::checksum::Checksum;
use volume_core_record::record::Record;

use crate::Error;
use crate::span::Span;
use crate::span::parts::SpanParts;
use crate::text_location::TextLocation;
use crate::text_location::parts::TextLocationParts;
use crate::usage::Usage;

pub const HEADER_SIZE: usize = 512;

const AREA_RESERVATION: u64 = 512;
const MAGIC: &[u8] = b" LVM2 x[5A%r0N*>";
const VERSION: u32 = 1;
const CHECKSUM_FIELD: usize = 0;
const MAGIC_FIELD: usize = 4;
const VERSION_FIELD: usize = 20;
const START_FIELD: usize = 24;
const SIZE_FIELD: usize = 32;
const LOCATION_LIST_FIELD: usize = 40;
const LOCATION_LENGTH: usize = 24;
const LOCATION_SIZE_FIELD: usize = 8;
const LOCATION_CHECKSUM_FIELD: usize = 16;
const LOCATION_FLAGS_FIELD: usize = 20;
const IGNORANCE_FLAG: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Header {
    start: u64,
    size: u64,
    text_locations: Vec<TextLocation>,
}

impl TryFrom<&[u8]> for Header {
    type Error = Error;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        let record = Record::from(bytes);
        let stored_value = record.try_u32(CHECKSUM_FIELD)?;
        let stored = Checksum::from(stored_value);
        let covered = record.try_bytes(MAGIC_FIELD, HEADER_SIZE - MAGIC_FIELD)?;
        let computed = Checksum::from(covered);
        if stored != computed {
            return Err(Error::ChecksumMismatch { stored, computed });
        }
        let magic = record.try_bytes(MAGIC_FIELD, MAGIC.len())?;
        if magic != MAGIC {
            return Err(Error::MagicMismatch);
        }
        let version = record.try_u32(VERSION_FIELD)?;
        if version != VERSION {
            return Err(Error::VersionRefusal { version });
        }
        let start = record.try_u64(START_FIELD)?;
        let size = record.try_u64(SIZE_FIELD)?;
        if size < AREA_RESERVATION {
            return Err(Error::AreaSizeRefusal { size });
        }
        let text_locations = Self::try_text_locations(record)?;
        Ok(Self {
            start,
            size,
            text_locations,
        })
    }
}

impl Header {
    fn try_text_locations(record: Record<'_>) -> Result<Vec<TextLocation>, Error> {
        let mut locations = Vec::new();
        let mut position = LOCATION_LIST_FIELD;
        while position + LOCATION_LENGTH <= HEADER_SIZE {
            let offset = record.try_u64(position)?;
            if offset == 0 {
                break;
            }
            let size = record.try_u64(position + LOCATION_SIZE_FIELD)?;
            let checksum_value = record.try_u32(position + LOCATION_CHECKSUM_FIELD)?;
            let flags = record.try_u32(position + LOCATION_FLAGS_FIELD)?;
            let usage = if flags & IGNORANCE_FLAG == 0 {
                Usage::Used
            } else {
                Usage::Ignored
            };
            let parts = TextLocationParts {
                offset,
                size,
                checksum: Checksum::from(checksum_value),
                usage,
            };
            locations.push(TextLocation::from(parts));
            position += LOCATION_LENGTH;
        }
        Ok(locations)
    }

    #[must_use]
    pub fn start(&self) -> u64 {
        self.start
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }

    #[must_use]
    pub fn maybe_text_location(&self) -> Option<&TextLocation> {
        self.text_locations
            .first()
            .filter(|location| location.usage() == Usage::Used)
    }

    pub fn try_text_spans(&self, location: &TextLocation) -> Result<Vec<Span>, Error> {
        let offset = location.offset();
        let size = location.size();
        let area_size = self.size;
        let refusal = Error::TextLocationRefusal {
            offset,
            size,
            area_size,
        };
        let capacity = area_size - AREA_RESERVATION;
        if offset < AREA_RESERVATION || offset >= area_size || size > capacity {
            return Err(refusal);
        }
        let room = area_size - offset;
        if size <= room {
            let parts = SpanParts {
                offset,
                length: size,
            };
            return Ok(vec![Span::from(parts)]);
        }
        let first_parts = SpanParts {
            offset,
            length: room,
        };
        let second_parts = SpanParts {
            offset: AREA_RESERVATION,
            length: size - room,
        };
        Ok(vec![Span::from(first_parts), Span::from(second_parts)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA_SIZE: u64 = 1_044_480;

    fn header_bytes(offset: u64, size: u64, flags: u32) -> Vec<u8> {
        let mut bytes = vec![0u8; HEADER_SIZE];
        bytes[4..20].copy_from_slice(MAGIC);
        bytes[20..24].copy_from_slice(&VERSION.to_le_bytes());
        bytes[24..32].copy_from_slice(&4096u64.to_le_bytes());
        bytes[32..40].copy_from_slice(&AREA_SIZE.to_le_bytes());
        bytes[40..48].copy_from_slice(&offset.to_le_bytes());
        bytes[48..56].copy_from_slice(&size.to_le_bytes());
        bytes[56..60].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        bytes[60..64].copy_from_slice(&flags.to_le_bytes());
        let checksum = Checksum::from(&bytes[4..]);
        bytes[..4].copy_from_slice(&checksum.value().to_le_bytes());
        bytes
    }

    fn span(offset: u64, length: u64) -> Span {
        let parts = SpanParts { offset, length };
        Span::from(parts)
    }

    #[test]
    fn a_header_yields_its_area_and_its_text_location() {
        let bytes = header_bytes(1024, 300, 0);

        let header = Header::try_from(bytes.as_slice());

        let parts = TextLocationParts {
            offset: 1024,
            size: 300,
            checksum: Checksum::from(0x1234_5678),
            usage: Usage::Used,
        };
        let expectation = Header {
            start: 4096,
            size: AREA_SIZE,
            text_locations: vec![TextLocation::from(parts)],
        };
        assert_eq!(header, Ok(expectation));
    }

    #[test]
    fn an_ignored_text_location_yields_no_text() -> Result<(), Error> {
        let bytes = header_bytes(1024, 300, IGNORANCE_FLAG);

        let header = Header::try_from(bytes.as_slice())?;

        assert_eq!(header.maybe_text_location(), None);
        Ok(())
    }

    #[test]
    fn a_header_with_a_changed_byte_is_refused_by_its_checksum() {
        let mut bytes = header_bytes(1024, 300, 0);
        bytes[100] = 1;

        let header = Header::try_from(bytes.as_slice());

        assert!(matches!(header, Err(Error::ChecksumMismatch { .. })));
    }

    #[test]
    fn a_text_inside_the_area_is_one_span() -> Result<(), Error> {
        let bytes = header_bytes(1024, 300, 0);
        let header = Header::try_from(bytes.as_slice())?;
        let location = header.text_locations[0];

        let spans = header.try_text_spans(&location);

        assert_eq!(spans, Ok(vec![span(1024, 300)]));
        Ok(())
    }

    #[test]
    fn a_text_beyond_the_end_wraps_behind_the_header_sector() -> Result<(), Error> {
        let bytes = header_bytes(AREA_SIZE - 200, 300, 0);
        let header = Header::try_from(bytes.as_slice())?;
        let location = header.text_locations[0];

        let spans = header.try_text_spans(&location);

        let expectation = vec![span(AREA_SIZE - 200, 200), span(512, 100)];
        assert_eq!(spans, Ok(expectation));
        Ok(())
    }

    #[test]
    fn a_text_inside_the_header_sector_is_refused() -> Result<(), Error> {
        let bytes = header_bytes(100, 300, 0);
        let header = Header::try_from(bytes.as_slice())?;
        let location = header.text_locations[0];

        let spans = header.try_text_spans(&location);

        let error = Error::TextLocationRefusal {
            offset: 100,
            size: 300,
            area_size: AREA_SIZE,
        };
        assert_eq!(spans, Err(error));
        Ok(())
    }
}

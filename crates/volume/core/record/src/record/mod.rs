use crate::Error;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Record<'bytes> {
    bytes: &'bytes [u8],
}

impl<'bytes> From<&'bytes [u8]> for Record<'bytes> {
    fn from(bytes: &'bytes [u8]) -> Self {
        Self { bytes }
    }
}

impl<'bytes> Record<'bytes> {
    pub fn try_bytes(&self, offset: usize, length: usize) -> Result<&'bytes [u8], Error> {
        let size = self.bytes.len();
        let truncation = Error::Truncation {
            offset,
            length,
            size,
        };
        let end = offset.checked_add(length).ok_or(truncation.clone())?;
        self.bytes.get(offset..end).ok_or(truncation)
    }

    pub fn try_u32(&self, offset: usize) -> Result<u32, Error> {
        let bytes = self.try_bytes(offset, 4)?;
        let mut field = [0u8; 4];
        field.copy_from_slice(bytes);
        Ok(u32::from_le_bytes(field))
    }

    pub fn try_u64(&self, offset: usize) -> Result<u64, Error> {
        let bytes = self.try_bytes(offset, 8)?;
        let mut field = [0u8; 8];
        field.copy_from_slice(bytes);
        Ok(u64::from_le_bytes(field))
    }

    #[must_use]
    pub fn bytes(&self) -> &'bytes [u8] {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_read_in_little_endian_order() {
        let bytes = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
        let record = Record::from(bytes.as_slice());

        let fields = [record.try_u32(0).map(u64::from), record.try_u64(1)];

        assert_eq!(fields, [Ok(0x0403_0201), Ok(0x0908_0706_0504_0302)]);
    }

    #[test]
    fn a_field_beyond_the_record_is_an_error() {
        let bytes = [0u8; 6];
        let record = Record::from(bytes.as_slice());

        let field = record.try_u32(4);

        let error = Error::Truncation {
            offset: 4,
            length: 4,
            size: 6,
        };
        assert_eq!(field, Err(error));
    }

    #[test]
    fn a_field_whose_end_overflows_is_an_error() {
        let bytes = [0u8; 6];
        let record = Record::from(bytes.as_slice());

        let field = record.try_bytes(usize::MAX, 2);

        let error = Error::Truncation {
            offset: usize::MAX,
            length: 2,
            size: 6,
        };
        assert_eq!(field, Err(error));
    }
}

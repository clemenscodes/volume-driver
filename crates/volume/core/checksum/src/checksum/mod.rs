const INITIAL_VALUE: u32 = 0xf597_a6cf;
const POLYNOMIAL: u32 = 0xedb8_8320;
const BIT_COUNT: u32 = 8;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Checksum {
    value: u32,
}

impl From<u32> for Checksum {
    fn from(value: u32) -> Self {
        Self { value }
    }
}

impl From<&[u8]> for Checksum {
    fn from(bytes: &[u8]) -> Self {
        let initial = Self {
            value: INITIAL_VALUE,
        };
        initial.extension(bytes)
    }
}

impl Checksum {
    #[must_use]
    pub fn value(self) -> u32 {
        self.value
    }

    #[must_use]
    pub fn extension(self, bytes: &[u8]) -> Self {
        let value = bytes.iter().fold(self.value, |accumulator, byte| {
            let start = accumulator ^ u32::from(*byte);
            (0..BIT_COUNT).fold(start, |remainder, _| {
                let mask = 0u32.wrapping_sub(remainder & 1);
                (remainder >> 1) ^ (POLYNOMIAL & mask)
            })
        });
        Self { value }
    }
}

impl core::fmt::Display for Checksum {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{:#010x}", self.value)
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use super::*;

    #[test]
    fn the_checksum_of_the_check_text_matches_the_algorithm_of_lvm2() {
        let bytes = b"123456789".as_slice();

        let checksum = Checksum::from(bytes);

        assert_eq!(checksum.value(), 0x4991_cf02);
    }

    #[test]
    fn the_checksum_of_no_bytes_is_the_initial_value() {
        let bytes = b"".as_slice();

        let checksum = Checksum::from(bytes);

        assert_eq!(checksum.value(), INITIAL_VALUE);
    }

    #[test]
    fn an_extension_continues_the_checksum_of_the_first_part() {
        let first_part = b"12345".as_slice();
        let second_part = b"6789".as_slice();

        let checksum = Checksum::from(first_part).extension(second_part);

        assert_eq!(checksum.value(), 0x4991_cf02);
    }

    #[test]
    fn a_checksum_reads_as_hexadecimal() {
        let checksum = Checksum::from(0x9f05_4f5f);

        let text = format!("{checksum}");

        assert_eq!(text, "0x9f054f5f");
    }
}

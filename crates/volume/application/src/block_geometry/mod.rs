pub mod parts;

use parts::BlockGeometryParts;

use crate::Error;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BlockGeometry {
    block_size: u32,
    last_block: u64,
}

impl TryFrom<BlockGeometryParts> for BlockGeometry {
    type Error = Error;

    fn try_from(parts: BlockGeometryParts) -> Result<Self, Self::Error> {
        let BlockGeometryParts {
            block_size,
            volume_size,
        } = parts;
        let refusal = Error::BlockSizeRefusal {
            block_size,
            volume_size,
        };
        let block_count = volume_size
            .checked_div(u64::from(block_size))
            .ok_or(refusal.clone())?;
        let last_block = block_count.checked_sub(1).ok_or(refusal)?;
        Ok(Self {
            block_size,
            last_block,
        })
    }
}

impl BlockGeometry {
    #[must_use]
    pub fn block_size(&self) -> u32 {
        self.block_size
    }

    #[must_use]
    pub fn last_block(&self) -> u64 {
        self.last_block
    }

    pub fn try_byte_offset(&self, block: u64, buffer_size: usize) -> Result<u64, Error> {
        let block_size = self.block_size;
        let last_block = self.last_block;
        let size_refusal = Error::BufferSizeRefusal {
            buffer_size,
            block_size,
        };
        let range_excess = Error::BlockRangeExcess {
            block,
            buffer_size,
            last_block,
        };
        let buffer_bytes = u64::try_from(buffer_size).map_err(|_| size_refusal.clone())?;
        let block_bytes = u64::from(block_size);
        if buffer_bytes % block_bytes != 0 {
            return Err(size_refusal);
        }
        let block_count = buffer_bytes / block_bytes;
        let block_end = block.checked_add(block_count).ok_or(range_excess.clone())?;
        if block > last_block || block_end > last_block + 1 {
            return Err(range_excess);
        }
        block.checked_mul(block_bytes).ok_or(range_excess)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry(block_size: u32, volume_size: u64) -> Result<BlockGeometry, Error> {
        let parts = BlockGeometryParts {
            block_size,
            volume_size,
        };
        BlockGeometry::try_from(parts)
    }

    #[test]
    fn a_volume_of_36_mebibytes_in_blocks_of_512_bytes_ends_at_the_block_73727() {
        let volume_size = 36 * 1_048_576;

        let last_block = geometry(512, volume_size).map(|geometry| geometry.last_block());

        assert_eq!(last_block, Ok(73_727));
    }

    #[test]
    fn a_block_size_of_zero_is_refused() {
        let volume_size = 4096;

        let result = geometry(0, volume_size);

        let error = Error::BlockSizeRefusal {
            block_size: 0,
            volume_size,
        };
        assert_eq!(result, Err(error));
    }

    #[test]
    fn a_read_of_whole_blocks_starts_at_its_byte_offset() -> Result<(), Error> {
        let geometry = geometry(4096, 16 * 4096)?;

        let offset = geometry.try_byte_offset(15, 4096);

        assert_eq!(offset, Ok(15 * 4096));
        Ok(())
    }

    #[test]
    fn a_buffer_of_a_partial_block_is_refused() -> Result<(), Error> {
        let geometry = geometry(4096, 16 * 4096)?;

        let offset = geometry.try_byte_offset(0, 100);

        let error = Error::BufferSizeRefusal {
            buffer_size: 100,
            block_size: 4096,
        };
        assert_eq!(offset, Err(error));
        Ok(())
    }

    #[test]
    fn a_read_beyond_the_last_block_is_refused() -> Result<(), Error> {
        let geometry = geometry(4096, 16 * 4096)?;

        let offset = geometry.try_byte_offset(15, 2 * 4096);

        let error = Error::BlockRangeExcess {
            block: 15,
            buffer_size: 2 * 4096,
            last_block: 15,
        };
        assert_eq!(offset, Err(error));
        Ok(())
    }
}

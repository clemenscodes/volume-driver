#![no_std]

pub mod parts;

use core::ffi::c_void;

use parts::DiskIoParts;
use r_efi::protocols::block_io;
use r_efi::protocols::disk_io;
use volume_application::disk_error::DiskError;
use volume_application::port::disk_reading::DiskReading;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DiskIo {
    disk_io: *mut disk_io::Protocol,
    block_io: *mut block_io::Protocol,
}

impl From<DiskIoParts> for DiskIo {
    fn from(parts: DiskIoParts) -> Self {
        let DiskIoParts { disk_io, block_io } = parts;
        Self { disk_io, block_io }
    }
}

impl DiskReading for DiskIo {
    fn try_read_disk(&self, offset: u64, buffer: &mut [u8]) -> Result<(), DiskError> {
        let media = unsafe { (*self.block_io).media };
        let media_identifier = unsafe { (*media).media_id };
        let read_disk = unsafe { (*self.disk_io).read_disk };
        let length = buffer.len();
        let target = buffer.as_mut_ptr().cast::<c_void>();
        let status = read_disk(self.disk_io, media_identifier, offset, length, target);
        if status.is_error() {
            let code = status.as_usize();
            Err(DiskError::from(code))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use r_efi::efi;

    use super::*;

    const MEDIA_IDENTIFIER: u32 = 7;

    extern "efiapi" fn read_disk(
        _protocol: *mut disk_io::Protocol,
        media_identifier: u32,
        offset: u64,
        length: usize,
        target: *mut c_void,
    ) -> efi::Status {
        if media_identifier != MEDIA_IDENTIFIER {
            return efi::Status::MEDIA_CHANGED;
        }
        let buffer = unsafe { core::slice::from_raw_parts_mut(target.cast::<u8>(), length) };
        buffer.fill(offset.to_le_bytes()[0]);
        efi::Status::SUCCESS
    }

    extern "efiapi" fn write_disk(
        _protocol: *mut disk_io::Protocol,
        _media_identifier: u32,
        _offset: u64,
        _length: usize,
        _source: *mut c_void,
    ) -> efi::Status {
        efi::Status::WRITE_PROTECTED
    }

    extern "efiapi" fn reset(
        _protocol: *mut block_io::Protocol,
        _verification: efi::Boolean,
    ) -> efi::Status {
        efi::Status::SUCCESS
    }

    extern "efiapi" fn read_blocks(
        _protocol: *mut block_io::Protocol,
        _media_identifier: u32,
        _block: efi::Lba,
        _length: usize,
        _target: *mut c_void,
    ) -> efi::Status {
        efi::Status::UNSUPPORTED
    }

    extern "efiapi" fn flush_blocks(_protocol: *mut block_io::Protocol) -> efi::Status {
        efi::Status::SUCCESS
    }

    fn media(media_id: u32) -> block_io::Media {
        block_io::Media {
            media_id,
            removable_media: false,
            media_present: true,
            logical_partition: true,
            read_only: true,
            write_caching: false,
            block_size: 512,
            io_align: 0,
            last_block: 1023,
            lowest_aligned_lba: 0,
            logical_blocks_per_physical_block: 0,
            optimal_transfer_length_granularity: 0,
        }
    }

    fn block_io(media: &block_io::Media) -> block_io::Protocol {
        block_io::Protocol {
            revision: block_io::REVISION,
            media: ptr::from_ref(media),
            reset,
            read_blocks,
            write_blocks: read_blocks,
            flush_blocks,
        }
    }

    fn disk_io() -> disk_io::Protocol {
        disk_io::Protocol {
            revision: disk_io::REVISION,
            read_disk,
            write_disk,
        }
    }

    #[test]
    fn a_read_passes_its_offset_and_the_current_media_to_the_firmware() {
        let media = media(MEDIA_IDENTIFIER);
        let mut block_io = block_io(&media);
        let mut disk_io = disk_io();
        let parts = DiskIoParts {
            disk_io: ptr::from_mut(&mut disk_io),
            block_io: ptr::from_mut(&mut block_io),
        };
        let mut buffer = [0u8; 3];

        let result = DiskIo::from(parts).try_read_disk(0x1fe, &mut buffer);

        assert_eq!(result, Ok(()));
        assert_eq!(buffer, [0xfe, 0xfe, 0xfe]);
    }

    #[test]
    fn an_error_of_the_firmware_is_kept_as_its_status() {
        let media = media(MEDIA_IDENTIFIER + 1);
        let mut block_io = block_io(&media);
        let mut disk_io = disk_io();
        let parts = DiskIoParts {
            disk_io: ptr::from_mut(&mut disk_io),
            block_io: ptr::from_mut(&mut block_io),
        };
        let mut buffer = [0u8; 3];

        let result = DiskIo::from(parts).try_read_disk(0, &mut buffer);

        let code = efi::Status::MEDIA_CHANGED.as_usize();
        assert_eq!(result, Err(DiskError::from(code)));
    }
}

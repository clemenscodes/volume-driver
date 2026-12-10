use r_efi::protocols::block_io;
use r_efi::protocols::disk_io;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct DiskIoParts {
    pub disk_io: *mut disk_io::Protocol,
    pub block_io: *mut block_io::Protocol,
}

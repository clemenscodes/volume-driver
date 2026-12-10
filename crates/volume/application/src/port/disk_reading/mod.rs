use crate::disk_error::DiskError;

pub trait DiskReading {
    fn try_read_disk(&self, offset: u64, buffer: &mut [u8]) -> Result<(), DiskError>;
}

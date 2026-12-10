use crate::disk_error::DiskError;
use crate::port::disk_reading::DiskReading;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct FailingDisk {
    error: DiskError,
}

impl From<DiskError> for FailingDisk {
    fn from(error: DiskError) -> Self {
        Self { error }
    }
}

impl DiskReading for FailingDisk {
    fn try_read_disk(&self, _offset: u64, _buffer: &mut [u8]) -> Result<(), DiskError> {
        Err(self.error)
    }
}

use r_efi::efi;
use r_efi::protocols::block_io;
use r_efi::protocols::device_path;
use volume_adapter_disk_reading_disk_io::DiskIo;
use volume_application::disk::Disk;
use volume_core_volume_group::linear_volume::LinearVolume;

pub struct ChildParts {
    pub controller: efi::Handle,
    pub image: efi::Handle,
    pub parent_media: block_io::Media,
    pub parent_path: *const device_path::Protocol,
    pub disk: Disk<DiskIo>,
    pub volume: LinearVolume,
}

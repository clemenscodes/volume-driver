pub mod parts;

use alloc::boxed::Box;
use core::ffi::c_void;
use core::ptr;

use parts::ChildParts;
use r_efi::efi;
use r_efi::protocols::block_io;
use r_efi::protocols::device_path;
use r_efi::protocols::disk_io;
use volume_adapter_disk_reading_disk_io::DiskIo;
use volume_application::Error;
use volume_application::block_geometry::BlockGeometry;
use volume_application::block_geometry::parts::BlockGeometryParts;
use volume_application::disk::Disk;
use volume_core_volume_group::linear_volume::LinearVolume;

use crate::firmware::Firmware;
use crate::volume_path::VolumePath;
use crate::volume_path::parts::VolumePathParts;

#[repr(C)]
pub struct Child {
    block_io: block_io::Protocol,
    media: block_io::Media,
    handle: efi::Handle,
    controller: efi::Handle,
    image: efi::Handle,
    path: VolumePath,
    disk: Disk<DiskIo>,
    volume: LinearVolume,
    geometry: BlockGeometry,
}

extern "efiapi" fn reset(
    _protocol: *mut block_io::Protocol,
    _verification: efi::Boolean,
) -> efi::Status {
    efi::Status::SUCCESS
}

extern "efiapi" fn read_blocks(
    protocol: *mut block_io::Protocol,
    media_identifier: u32,
    block: efi::Lba,
    buffer_size: usize,
    buffer: *mut c_void,
) -> efi::Status {
    let child = unsafe { &*protocol.cast::<Child>() };
    match child.try_read_blocks(media_identifier, block, buffer_size, buffer) {
        Ok(()) => efi::Status::SUCCESS,
        Err(status) => status,
    }
}

extern "efiapi" fn write_blocks(
    protocol: *mut block_io::Protocol,
    media_identifier: u32,
    _block: efi::Lba,
    _buffer_size: usize,
    _buffer: *mut c_void,
) -> efi::Status {
    let child = unsafe { &*protocol.cast::<Child>() };
    if media_identifier == child.media.media_id {
        efi::Status::WRITE_PROTECTED
    } else {
        efi::Status::MEDIA_CHANGED
    }
}

extern "efiapi" fn flush_blocks(_protocol: *mut block_io::Protocol) -> efi::Status {
    efi::Status::SUCCESS
}

fn read_status(error: &Error) -> efi::Status {
    match error {
        Error::BufferSizeRefusal { .. } => efi::Status::BAD_BUFFER_SIZE,
        Error::BlockRangeExcess { .. } | Error::VolumeRangeExcess { .. } => {
            efi::Status::INVALID_PARAMETER
        }
        Error::DiskRead { .. }
        | Error::Label { .. }
        | Error::MetadataArea { .. }
        | Error::MetadataAreaAbsence
        | Error::TextChecksumMismatch { .. }
        | Error::TextSizeExcess { .. }
        | Error::TextEncoding
        | Error::Configuration { .. }
        | Error::VolumeGroup { .. }
        | Error::PhysicalVolumeAbsence { .. }
        | Error::BlockSizeRefusal { .. } => efi::Status::DEVICE_ERROR,
    }
}

impl Child {
    pub fn try_install(parts: ChildParts) -> Result<(), efi::Status> {
        let ChildParts {
            controller,
            image,
            parent_media,
            parent_path,
            disk,
            volume,
        } = parts;
        let geometry_parts = BlockGeometryParts {
            block_size: parent_media.block_size,
            volume_size: volume.size(),
        };
        let geometry =
            BlockGeometry::try_from(geometry_parts).map_err(|_| efi::Status::UNSUPPORTED)?;
        let parent_nodes = VolumePath::parent_nodes(parent_path);
        let path_parts = VolumePathParts {
            parent_nodes,
            identifier: volume.identifier(),
        };
        let path = VolumePath::try_from(path_parts)?;
        let media = block_io::Media {
            media_id: parent_media.media_id,
            removable_media: parent_media.removable_media,
            media_present: true,
            logical_partition: true,
            read_only: true,
            write_caching: false,
            block_size: geometry.block_size(),
            io_align: 0,
            last_block: geometry.last_block(),
            lowest_aligned_lba: 0,
            logical_blocks_per_physical_block: 0,
            optimal_transfer_length_granularity: 0,
        };
        let block_io = block_io::Protocol {
            revision: block_io::REVISION,
            media: ptr::null(),
            reset,
            read_blocks,
            write_blocks,
            flush_blocks,
        };
        let child = Box::new(Self {
            block_io,
            media,
            handle: ptr::null_mut(),
            controller,
            image,
            path,
            disk,
            volume,
            geometry,
        });
        let pointer = Box::into_raw(child);
        let installation = unsafe { Self::try_publish(pointer) };
        if installation.is_err() {
            drop(unsafe { Box::from_raw(pointer) });
        }
        installation
    }

    unsafe fn try_publish(pointer: *mut Self) -> Result<(), efi::Status> {
        let firmware = Firmware::try_from(())?;
        let child = unsafe { &mut *pointer };
        child.block_io.media = &raw const child.media;
        let path_interface = child.path.as_mut_ptr().cast::<c_void>();
        let block_interface = (&raw mut child.block_io).cast::<c_void>();
        firmware.try_install_protocol(
            &mut child.handle,
            &device_path::PROTOCOL_GUID,
            path_interface,
        )?;
        if let Err(status) = firmware.try_install_protocol(
            &mut child.handle,
            &block_io::PROTOCOL_GUID,
            block_interface,
        ) {
            firmware.try_uninstall_protocol(
                child.handle,
                &device_path::PROTOCOL_GUID,
                path_interface,
            )?;
            return Err(status);
        }
        let opening = firmware.try_open_protocol(
            child.controller,
            &disk_io::PROTOCOL_GUID,
            child.image,
            child.handle,
            efi::OPEN_PROTOCOL_BY_CHILD_CONTROLLER,
        );
        if let Err(status) = opening {
            firmware.try_uninstall_protocol(
                child.handle,
                &block_io::PROTOCOL_GUID,
                block_interface,
            )?;
            firmware.try_uninstall_protocol(
                child.handle,
                &device_path::PROTOCOL_GUID,
                path_interface,
            )?;
            return Err(status);
        }
        Ok(())
    }

    pub fn try_uninstall(
        handle: efi::Handle,
        controller: efi::Handle,
        image: efi::Handle,
    ) -> Result<(), efi::Status> {
        let firmware = Firmware::try_from(())?;
        let interface = firmware.try_open_protocol(
            handle,
            &block_io::PROTOCOL_GUID,
            image,
            controller,
            efi::OPEN_PROTOCOL_GET_PROTOCOL,
        )?;
        let pointer = interface.cast::<Self>();
        let child = unsafe { &mut *pointer };
        let path_interface = child.path.as_mut_ptr().cast::<c_void>();
        let block_interface = (&raw mut child.block_io).cast::<c_void>();
        firmware.try_close_protocol(controller, &disk_io::PROTOCOL_GUID, image, handle)?;
        let removal = firmware
            .try_uninstall_protocol(handle, &block_io::PROTOCOL_GUID, block_interface)
            .and_then(|()| {
                firmware.try_uninstall_protocol(handle, &device_path::PROTOCOL_GUID, path_interface)
            });
        if let Err(status) = removal {
            firmware.try_open_protocol(
                controller,
                &disk_io::PROTOCOL_GUID,
                image,
                handle,
                efi::OPEN_PROTOCOL_BY_CHILD_CONTROLLER,
            )?;
            return Err(status);
        }
        drop(unsafe { Box::from_raw(pointer) });
        Ok(())
    }

    fn try_read_blocks(
        &self,
        media_identifier: u32,
        block: efi::Lba,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Result<(), efi::Status> {
        if media_identifier != self.media.media_id {
            return Err(efi::Status::MEDIA_CHANGED);
        }
        if buffer_size == 0 {
            return Ok(());
        }
        if buffer.is_null() {
            return Err(efi::Status::INVALID_PARAMETER);
        }
        let offset = self
            .geometry
            .try_byte_offset(block, buffer_size)
            .map_err(|error| read_status(&error))?;
        let target = unsafe { core::slice::from_raw_parts_mut(buffer.cast::<u8>(), buffer_size) };
        self.disk
            .try_read_volume(&self.volume, offset, target)
            .map_err(|error| read_status(&error))
    }
}

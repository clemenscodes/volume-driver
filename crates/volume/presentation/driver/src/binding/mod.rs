use alloc::boxed::Box;
use core::ffi::c_void;

use r_efi::efi;
use r_efi::protocols::block_io;
use r_efi::protocols::device_path;
use r_efi::protocols::disk_io;
use r_efi::protocols::driver_binding;
use r_efi::protocols::loaded_image;
use volume_adapter_disk_reading_disk_io::DiskIo;
use volume_adapter_disk_reading_disk_io::parts::DiskIoParts;
use volume_application::Error;
use volume_application::disk::Disk;

use crate::child::Child;
use crate::child::parts::ChildParts;
use crate::firmware::Firmware;

const BINDING_VERSION: u32 = 0x10;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Binding {
    image: efi::Handle,
    controller: efi::Handle,
}

extern "efiapi" fn supported(
    protocol: *mut driver_binding::Protocol,
    controller: efi::Handle,
    _remaining_path: *mut device_path::Protocol,
) -> efi::Status {
    let image = unsafe { (*protocol).driver_binding_handle };
    let binding = Binding { image, controller };
    match binding.try_support() {
        Ok(()) => efi::Status::SUCCESS,
        Err(status) => status,
    }
}

extern "efiapi" fn start(
    protocol: *mut driver_binding::Protocol,
    controller: efi::Handle,
    _remaining_path: *mut device_path::Protocol,
) -> efi::Status {
    let image = unsafe { (*protocol).driver_binding_handle };
    let binding = Binding { image, controller };
    match binding.try_start() {
        Ok(()) => efi::Status::SUCCESS,
        Err(status) => status,
    }
}

extern "efiapi" fn stop(
    protocol: *mut driver_binding::Protocol,
    controller: efi::Handle,
    child_count: usize,
    child_handles: *mut efi::Handle,
) -> efi::Status {
    let image = unsafe { (*protocol).driver_binding_handle };
    let binding = Binding { image, controller };
    let children = if child_count == 0 || child_handles.is_null() {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(child_handles, child_count) }
    };
    match binding.try_stop(children) {
        Ok(()) => efi::Status::SUCCESS,
        Err(status) => status,
    }
}

extern "efiapi" fn unload(image: efi::Handle) -> efi::Status {
    match Binding::try_uninstall(image) {
        Ok(()) => efi::Status::SUCCESS,
        Err(status) => status,
    }
}

fn discovery_status(error: &Error) -> efi::Status {
    match error {
        Error::DiskRead { .. } => efi::Status::DEVICE_ERROR,
        Error::Label { .. }
        | Error::MetadataArea { .. }
        | Error::MetadataAreaAbsence
        | Error::TextChecksumMismatch { .. }
        | Error::TextSizeExcess { .. }
        | Error::TextEncoding
        | Error::Configuration { .. }
        | Error::VolumeGroup { .. }
        | Error::PhysicalVolumeAbsence { .. }
        | Error::VolumeRangeExcess { .. }
        | Error::BlockSizeRefusal { .. }
        | Error::BufferSizeRefusal { .. }
        | Error::BlockRangeExcess { .. } => efi::Status::UNSUPPORTED,
    }
}

impl Binding {
    pub fn try_install(image: efi::Handle) -> Result<(), efi::Status> {
        let firmware = Firmware::try_from(())?;
        let protocol = Box::new(driver_binding::Protocol {
            supported,
            start,
            stop,
            version: BINDING_VERSION,
            image_handle: image,
            driver_binding_handle: image,
        });
        let pointer = Box::into_raw(protocol);
        let mut handle = image;
        let interface = pointer.cast::<c_void>();
        if let Err(status) =
            firmware.try_install_protocol(&mut handle, &driver_binding::PROTOCOL_GUID, interface)
        {
            drop(unsafe { Box::from_raw(pointer) });
            return Err(status);
        }
        let loaded_image = firmware
            .try_handle_protocol(image, &loaded_image::PROTOCOL_GUID)?
            .cast::<loaded_image::Protocol>();
        unsafe { (*loaded_image).unload = Some(unload) };
        Ok(())
    }

    fn try_uninstall(image: efi::Handle) -> Result<(), efi::Status> {
        let firmware = Firmware::try_from(())?;
        for controller in firmware.try_locate_handles()? {
            firmware.try_disconnect_controller(controller, image)?;
        }
        let interface = firmware.try_handle_protocol(image, &driver_binding::PROTOCOL_GUID)?;
        firmware.try_uninstall_protocol(image, &driver_binding::PROTOCOL_GUID, interface)?;
        drop(unsafe { Box::from_raw(interface.cast::<driver_binding::Protocol>()) });
        Ok(())
    }

    fn try_disk(self, disk_io: *mut c_void) -> Result<Disk<DiskIo>, efi::Status> {
        let firmware = Firmware::try_from(())?;
        let block_io = firmware.try_open_protocol(
            self.controller,
            &block_io::PROTOCOL_GUID,
            self.image,
            self.controller,
            efi::OPEN_PROTOCOL_GET_PROTOCOL,
        )?;
        let parts = DiskIoParts {
            disk_io: disk_io.cast::<disk_io::Protocol>(),
            block_io: block_io.cast::<block_io::Protocol>(),
        };
        let adapter = DiskIo::from(parts);
        Ok(Disk::from(adapter))
    }

    fn try_open_disk_io(self) -> Result<*mut c_void, efi::Status> {
        let firmware = Firmware::try_from(())?;
        firmware.try_open_protocol(
            self.controller,
            &disk_io::PROTOCOL_GUID,
            self.image,
            self.controller,
            efi::OPEN_PROTOCOL_BY_DRIVER,
        )
    }

    fn try_close_disk_io(self) -> Result<(), efi::Status> {
        let firmware = Firmware::try_from(())?;
        firmware.try_close_protocol(
            self.controller,
            &disk_io::PROTOCOL_GUID,
            self.image,
            self.controller,
        )
    }

    fn try_parent_path(self) -> Result<*const device_path::Protocol, efi::Status> {
        let firmware = Firmware::try_from(())?;
        let interface = firmware.try_open_protocol(
            self.controller,
            &device_path::PROTOCOL_GUID,
            self.image,
            self.controller,
            efi::OPEN_PROTOCOL_GET_PROTOCOL,
        )?;
        Ok(interface.cast::<device_path::Protocol>().cast_const())
    }

    fn try_support(self) -> Result<(), efi::Status> {
        let disk_io = self.try_open_disk_io()?;
        let label = self.try_parent_path().and_then(|_| {
            let disk = self.try_disk(disk_io)?;
            disk.try_read_label()
                .map_err(|error| discovery_status(&error))
        });
        self.try_close_disk_io()?;
        label.map(|_| ())
    }

    fn try_start(self) -> Result<(), efi::Status> {
        let disk_io = self.try_open_disk_io()?;
        let start = self.try_start_children(disk_io);
        if start.is_err() {
            self.try_close_disk_io()?;
        }
        start
    }

    fn try_start_children(self, disk_io: *mut c_void) -> Result<(), efi::Status> {
        let firmware = Firmware::try_from(())?;
        let parent_path = self.try_parent_path()?;
        let disk = self.try_disk(disk_io)?;
        let block_io = firmware
            .try_open_protocol(
                self.controller,
                &block_io::PROTOCOL_GUID,
                self.image,
                self.controller,
                efi::OPEN_PROTOCOL_GET_PROTOCOL,
            )?
            .cast::<block_io::Protocol>();
        let parent_media = unsafe { *(*block_io).media };
        let inventory = disk
            .try_discover_volumes()
            .map_err(|error| discovery_status(&error))?;
        let mut child_count = 0usize;
        let mut first_error = None;
        for volume in inventory.into_volumes() {
            let parts = ChildParts {
                controller: self.controller,
                image: self.image,
                parent_media,
                parent_path,
                disk,
                volume,
            };
            match Child::try_install(parts) {
                Ok(()) => child_count += 1,
                Err(status) => {
                    first_error.get_or_insert(status);
                }
            }
        }
        if child_count > 0 {
            return Ok(());
        }
        let status = first_error.unwrap_or(efi::Status::NOT_FOUND);
        Err(status)
    }

    fn try_stop(self, children: &[efi::Handle]) -> Result<(), efi::Status> {
        if children.is_empty() {
            return self.try_close_disk_io();
        }
        let mut first_error = None;
        for child in children {
            if let Err(status) = Child::try_uninstall(*child, self.controller, self.image) {
                first_error.get_or_insert(status);
            }
        }
        match first_error {
            Some(status) => Err(status),
            None => Ok(()),
        }
    }
}

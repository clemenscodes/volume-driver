use alloc::vec::Vec;
use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::AtomicPtr;
use core::sync::atomic::Ordering;

use r_efi::efi;

static SYSTEM_TABLE: AtomicPtr<efi::SystemTable> = AtomicPtr::new(ptr::null_mut());

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Firmware {
    boot_services: *mut efi::BootServices,
}

impl TryFrom<()> for Firmware {
    type Error = efi::Status;

    fn try_from((): ()) -> Result<Self, Self::Error> {
        let system_table = SYSTEM_TABLE.load(Ordering::Acquire);
        let maybe_table = unsafe { system_table.as_ref() };
        let table = maybe_table.ok_or(efi::Status::NOT_READY)?;
        let boot_services = table.boot_services;
        if boot_services.is_null() {
            return Err(efi::Status::NOT_READY);
        }
        Ok(Self { boot_services })
    }
}

fn outcome(status: efi::Status) -> Result<(), efi::Status> {
    if status.is_error() {
        Err(status)
    } else {
        Ok(())
    }
}

fn guid_pointer(guid: &efi::Guid) -> *mut efi::Guid {
    ptr::from_ref(guid).cast_mut()
}

impl Firmware {
    pub fn store(system_table: *mut efi::SystemTable) {
        SYSTEM_TABLE.store(system_table, Ordering::Release);
    }

    fn boot_services(self) -> &'static efi::BootServices {
        unsafe { &*self.boot_services }
    }

    pub fn try_allocate_pool(self, size: usize) -> Result<*mut c_void, efi::Status> {
        let boot_services = self.boot_services();
        let mut buffer = ptr::null_mut();
        let status = (boot_services.allocate_pool)(efi::BOOT_SERVICES_DATA, size, &raw mut buffer);
        outcome(status)?;
        Ok(buffer)
    }

    pub fn try_free_pool(self, buffer: *mut c_void) -> Result<(), efi::Status> {
        let boot_services = self.boot_services();
        let status = (boot_services.free_pool)(buffer);
        outcome(status)
    }

    pub fn release_pool(self, buffer: *mut c_void) {
        let boot_services = self.boot_services();
        (boot_services.free_pool)(buffer);
    }

    pub fn try_open_protocol(
        self,
        handle: efi::Handle,
        guid: &efi::Guid,
        agent: efi::Handle,
        controller: efi::Handle,
        attributes: u32,
    ) -> Result<*mut c_void, efi::Status> {
        let boot_services = self.boot_services();
        let mut interface = ptr::null_mut();
        let guid_address = guid_pointer(guid);
        let status = (boot_services.open_protocol)(
            handle,
            guid_address,
            &raw mut interface,
            agent,
            controller,
            attributes,
        );
        outcome(status)?;
        Ok(interface)
    }

    pub fn try_close_protocol(
        self,
        handle: efi::Handle,
        guid: &efi::Guid,
        agent: efi::Handle,
        controller: efi::Handle,
    ) -> Result<(), efi::Status> {
        let boot_services = self.boot_services();
        let guid_address = guid_pointer(guid);
        let status = (boot_services.close_protocol)(handle, guid_address, agent, controller);
        outcome(status)
    }

    pub fn try_install_protocol(
        self,
        handle: &mut efi::Handle,
        guid: &efi::Guid,
        interface: *mut c_void,
    ) -> Result<(), efi::Status> {
        let boot_services = self.boot_services();
        let guid_address = guid_pointer(guid);
        let status = (boot_services.install_protocol_interface)(
            ptr::from_mut(handle),
            guid_address,
            efi::NATIVE_INTERFACE,
            interface,
        );
        outcome(status)
    }

    pub fn try_uninstall_protocol(
        self,
        handle: efi::Handle,
        guid: &efi::Guid,
        interface: *mut c_void,
    ) -> Result<(), efi::Status> {
        let boot_services = self.boot_services();
        let guid_address = guid_pointer(guid);
        let status = (boot_services.uninstall_protocol_interface)(handle, guid_address, interface);
        outcome(status)
    }

    pub fn try_handle_protocol(
        self,
        handle: efi::Handle,
        guid: &efi::Guid,
    ) -> Result<*mut c_void, efi::Status> {
        let boot_services = self.boot_services();
        let mut interface = ptr::null_mut();
        let guid_address = guid_pointer(guid);
        let status = (boot_services.handle_protocol)(handle, guid_address, &raw mut interface);
        outcome(status)?;
        Ok(interface)
    }

    pub fn try_locate_handles(self) -> Result<Vec<efi::Handle>, efi::Status> {
        let boot_services = self.boot_services();
        let mut count = 0usize;
        let mut buffer: *mut efi::Handle = ptr::null_mut();
        let status = (boot_services.locate_handle_buffer)(
            efi::ALL_HANDLES,
            ptr::null_mut(),
            ptr::null_mut(),
            &raw mut count,
            &raw mut buffer,
        );
        outcome(status)?;
        let handles = unsafe { core::slice::from_raw_parts(buffer, count) }.to_vec();
        self.try_free_pool(buffer.cast::<c_void>())?;
        Ok(handles)
    }

    pub fn try_disconnect_controller(
        self,
        controller: efi::Handle,
        driver_image: efi::Handle,
    ) -> Result<(), efi::Status> {
        let boot_services = self.boot_services();
        let status =
            (boot_services.disconnect_controller)(controller, driver_image, ptr::null_mut());
        outcome(status)
    }
}

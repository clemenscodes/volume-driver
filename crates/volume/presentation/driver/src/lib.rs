#![no_std]

extern crate alloc;

mod binding;
mod child;
mod firmware;
mod pool_allocator;
mod volume_path;

use r_efi::efi;

use crate::binding::Binding;
use crate::firmware::Firmware;
use crate::pool_allocator::PoolAllocator;

#[global_allocator]
static ALLOCATOR: PoolAllocator = PoolAllocator;

#[panic_handler]
fn panic(_information: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(
    image_handle: efi::Handle,
    system_table: *mut efi::SystemTable,
) -> efi::Status {
    Firmware::store(system_table);
    match Binding::try_install(image_handle) {
        Ok(()) => efi::Status::SUCCESS,
        Err(status) => status,
    }
}

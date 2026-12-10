use core::alloc::GlobalAlloc;
use core::alloc::Layout;
use core::ffi::c_void;
use core::ptr;

use crate::firmware::Firmware;

const POOL_ALIGNMENT: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct PoolAllocator;

unsafe impl GlobalAlloc for PoolAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() > POOL_ALIGNMENT {
            return ptr::null_mut();
        }
        let size = layout.size();
        let allocation =
            Firmware::try_from(()).and_then(|firmware| firmware.try_allocate_pool(size));
        match allocation {
            Ok(buffer) => buffer.cast::<u8>(),
            Err(_) => ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, buffer: *mut u8, _layout: Layout) {
        if let Ok(firmware) = Firmware::try_from(()) {
            let pool_buffer = buffer.cast::<c_void>();
            firmware.release_pool(pool_buffer);
        }
    }
}

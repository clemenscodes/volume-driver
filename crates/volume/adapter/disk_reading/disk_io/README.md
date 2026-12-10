# volume_adapter_disk_reading_disk_io

The port `disk_reading` over the firmware: `DiskIo` holds the `EFI_DISK_IO_PROTOCOL` and the
`EFI_BLOCK_IO_PROTOCOL` of the parent device and reads through `ReadDisk` with the media identifier
that the block protocol carries at the time of the read. A status of the firmware that is an error
becomes a `DiskError` with its code.

The crate admits `unsafe`, as the boundary to the firmware requires: it dereferences the pointers
of the two protocols and calls a function of the firmware through its pointer. Its tests call
functions of the calling convention `efiapi` that stand in for the firmware.

# volume_presentation_driver

The image of UEFI, `volume_driver_x64.efi`, of the subsystem EFI boot service driver. Its entry
`efi_main` keeps the system table and installs `EFI_DRIVER_BINDING_PROTOCOL` on its own image
handle, and sets the function `Unload` of its loaded image.

- `Supported` opens `EFI_DISK_IO_PROTOCOL` of a controller by driver, which fails where another
  driver, such as the partition driver of a disk with a partition table, already holds it, requires
  `EFI_BLOCK_IO_PROTOCOL` and a device path, and accepts the controller only where the first four
  sectors carry an LVM2 label.
- `Start` opens the disk protocol by driver, discovers the volumes, and installs one child handle
  per linear volume. A child carries `EFI_BLOCK_IO_PROTOCOL` of the revision 1, read only, with the
  media identifier and the block size of the parent, a last block from the size of the volume, and
  `LogicalPartition` set, and the device path of the volume, and opens the disk protocol of the
  parent by child controller. A controller without a linear volume is refused.
- `Stop` uninstalls the children it receives, and closes the disk protocol where it receives none.
- `Unload` disconnects the driver from every controller and uninstalls its binding.

The firmware itself adds `EFI_DISK_IO_PROTOCOL` to a child through its own disk driver, and its FAT
driver adds `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL` where the volume holds a FAT file system. A file
system driver of EfiFs, which binds to the disk protocol, mounts its file system on a child the
same way. The check `end_to_end` shows all three with OVMF, the last with ext4.

The device path of a volume is the device path of its parent followed by one node of the type
media, 4, and the subtype vendor, 3, with the vendor GUID `bf9adcd7-9cf2-4f67-974b-817efee36bb6`
and, as its data, the 38 ASCII characters of the identifier of the logical volume in the form of
the metadata, without a terminating zero:

```
PciRoot(0x0)/Pci(0x1,0x0)/HD(2,GPT,<partition>)/VenMedia(BF9ADCD7-9CF2-4F67-974B-817EFEE36BB6,<identifier in hexadecimal>)
```

The identifier of a logical volume never changes while it exists, so the path stays the same from
boot to boot and a `Boot####` entry names a file on the volume with that path followed by its file
path.

The crate admits `unsafe`, as the boundary to the firmware requires: it receives and dereferences
the pointers of the firmware, installs interfaces the firmware calls, and allocates its memory
from the pool of the boot services. Its memory comes from `AllocatePool` with an alignment of 8
bytes, so an allocation of a greater alignment fails, and the release of memory has no way to
report an error of `FreePool`. A panic halts the processor in a loop. The crate builds for the
target `x86_64-unknown-uefi` alone, so the workspace leaves it out of its default members and the
check `clippy` reads it for that target.

# volume-driver

A driver of UEFI that makes the logical volumes of LVM2 readable by the firmware. Loaded before the
boot manager starts an entry, it binds to every partition, or whole disk, that carries the label of
an LVM2 physical volume, reads the metadata of its volume group, and gives every visible linear
logical volume on that physical volume a handle of its own with `EFI_BLOCK_IO_PROTOCOL` and a
device path. The firmware does the rest: its own drivers add `EFI_DISK_IO_PROTOCOL` and, where the
volume holds a FAT file system, `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`, so a `Boot####` entry can start
a signed EFI kernel from a logical volume and the kernel finds its `initrd=` on the same volume.

The driver is the image `lib/volume-driver/volume_driver_x64.efi` of the package
`packages.x86_64-linux.default`, also named `packages.x86_64-linux.driver`: a PE32+ image of the
subsystem 11, an EFI boot service driver. It reads and never writes. `nix flake check` runs every
check, and `docs` states the rules of the repository and how the driver works.

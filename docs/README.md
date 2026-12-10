# Documents

The documents of the repository. `STYLE.md` states the rules every file of the repository follows,
and every directory with a `default.nix` or a `Cargo.toml` states in its own `README.md` what it is
for.

## How it works

LVM2 keeps on every physical volume a label in one of its first four sectors, usually the sector 1,
with the identifier of the physical volume and the location of its data area and of its metadata
areas. A metadata area starts with a header of one sector that locates the current metadata text in
a ring buffer: a text that passes the end of the area continues behind the header. The text, in
the configuration format of LVM2, describes the whole volume group: its extent size, its physical
volumes with the start of their data, and its logical volumes, each a list of segments, a range of
extents of the logical volume, with its type and, for the type `striped` with one stripe, the
physical volume and the extent where it lies. Such a logical volume is linear, and every block of
it lies at a fixed offset of one physical volume.

The driver reads exactly this. On a controller with the disk protocol of the firmware and an LVM2
label, it reads the label, the header of the first sound metadata area and its text, verifies the
checksums of LVM2 on all three, finds its own physical volume in the volume group by the identifier
of the label, and exposes every visible logical volume whose segments are all linear on that
physical volume and cover it without a gap. It refuses every other logical volume, such as one of
the type `raid1`, `thin` or `striped` with several stripes, or one that lies partly on another
physical volume, and the remaining volumes are still exposed. It leaves out a hidden logical
volume, such as an internal volume of a pool, as LVM2 shows none of them below `/dev`.

A read of blocks from an exposed volume becomes one read of the disk protocol per segment it
touches. The volume is read only: its media says so, and a write fails with
`EFI_WRITE_PROTECTED`.

The sources the format follows are `lib/label/label.h`, `lib/format_text/layout.h`,
`lib/format_text/format-text.c` and `lib/misc/crc.c` of LVM2, `grub-core/disk/lvm.c` of GRUB and
`sys/geom/linux_lvm/g_linux_lvm.c` of FreeBSD.

## Interface of the firmware

The driver uses `r-efi`, the crate of the definitions of the UEFI specification that the standard
library of Rust itself uses for its target UEFI, pinned at the version the source of that standard
library vendors. A driver installs interfaces that the firmware calls, a driver binding and a
block protocol whose first field is the protocol and whose further fields are the state of the
volume, so the raw definitions fit it better than the wrappers of the crate `uefi`, which serve an
application that calls the firmware.

## File systems on a volume

The driver exposes blocks, never files. The FAT driver of the firmware mounts a FAT32 file system
on a child directly, and a driver of EfiFs, such as `zfs_x64.efi`, `btrfs_x64.efi` or
`ext2_x64.efi`, mounts its file system on the same child, since the disk driver of the firmware adds
`EFI_DISK_IO_PROTOCOL` to every handle with a block protocol. The check `end_to_end` reads a file
through both.

## Device path and boot entries

Every exposed volume has the device path of its parent with one vendor node of the type media
appended, `VenMedia(BF9ADCD7-9CF2-4F67-974B-817EFEE36BB6,<data>)`, whose data are the 38 ASCII
characters of the identifier of the logical volume as `lvs -o lv_uuid` prints it. A `Boot####`
entry that starts a kernel from a logical volume names that path followed by the file path of the
kernel, such as
`HD(2,GPT,<partition>)/VenMedia(BF9ADCD7-9CF2-4F67-974B-817EFEE36BB6,<data>)/\EFI\Linux\kernel.efi`,
and the driver must be loaded before the boot manager starts the entry, through a `Driver####`
entry with the attribute `LOAD_OPTION_FORCE_RECONNECT` or from the firmware volume itself.

## Decisions of the owner

- 2026-12-10: the firmware reads logical volumes of LVM2 through a driver of UEFI written in Rust,
  in a repository of its own, kept locally first and published by the owner, so the firmware's own
  FAT driver mounts a FAT32 file system on a linear logical volume and `Boot####` entries start an
  EFI kernel from it.

## What no check verifies

The check `end_to_end` runs OVMF of EDK II alone. The behavior on other firmware, such as AMI Aptio
or Insyde, is not verified: whether it loads a `Driver####` entry, reconnects the controllers after
it, connects a child that a driver of a later image installs, and accepts a vendor node of the
type media in the device path of a `Boot####` entry. A physical volume on a disk with blocks of
4096 bytes, a metadata area other than the first, and `Unload` are verified by no check either.

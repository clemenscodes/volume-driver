# End to end

The check that boots OVMF in QEMU, without KVM, from a disk the check writes itself, loads the
driver and reads a logical volume through the firmware.

The disk is written in the sandbox without root and without the device mapper:

- `sgdisk` writes a GPT with an EFI system partition of 8 MiB and a partition of 61 MiB of the type
  LVM, with fixed GUIDs.
- mtools writes the system partition, with the UEFI shell of `edk2-uefi-shell` as
  `\EFI\BOOT\BOOTX64.EFI`, the driver, the driver `ext2_x64.efi` of `efifs` and
  `foreign_code/startup.nsh`, and a FAT32 file system of 36 MiB with one sector per cluster for the
  logical volume `boot`, with a filler of 21 MiB, the file `foreign_code/volume.txt` behind it and
  the shell again as `\EFI\shell.efi`.
- `mke2fs -d` writes an ext4 file system of 16 MiB with `foreign_code/root.txt` for the logical
  volume `root`, which lies in one segment at the extent 11.
- `dd` places the file system on the physical volume in two segments in reverse order, the first
  20 MiB at the extent 4 and the remaining 16 MiB at the extent 0, so the text lies in the second
  segment.
- `physical_volume.c` writes the label in the sector 1, the header of the metadata area at the
  byte 4096 and the text `foreign_code/volume_group.txt` 200 bytes before the end of the area, so
  the text wraps around behind the header, with the checksums of LVM2.

`pvck` of lvm2 then reads the partition as a file and dumps its metadata text, which must equal
the text the check wrote, so lvm2 itself accepts the label, the header, the wrapped text and their
checksums.

The volume group `firmware` holds four logical volumes: `boot`, linear on the physical volume in
two segments, `root`, linear in one segment, `mirror`, of the type `raid1`, and `spread`, on a
second physical volume that the disk lacks. The driver must expose `boot` and `root` alone.

The shell skips its countdown on a key the check sends once it appears on the serial console and
runs `startup.nsh`: it loads the driver and `ext2_x64.efi`, maps the file systems anew, finds each
volume by its file, prints `volume.txt` through the FAT driver of the firmware and `root.txt`
through the ext4 driver of EfiFs stacked on the child, starts the shell on `boot` as an image,
which prints a line and exits, reconnects every controller, which stops and starts every driver,
prints both files again and powers the machine off. The check refuses a machine that fails or does
not stop within 20 seconds, and a console without each text twice, without the line of the started
image, or without the vendor node of the device path of `boot` in both mappings. The machine takes
about 3 seconds.

EfiFs binds to `EFI_DISK_IO_PROTOCOL`, so its reading of `root` also shows that the disk driver of
OVMF adds that protocol to a child of the driver by itself. A ZFS pool needs the kernel module of
ZFS to be written, which the sandbox lacks, so ext4 stands in for every file system of EfiFs; the
driver offers each of them the same child.

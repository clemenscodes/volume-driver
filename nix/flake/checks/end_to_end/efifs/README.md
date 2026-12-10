# Efifs

The file system drivers of EfiFs v1.13 of Pete Batard, the read only file systems of GRUB as
drivers of UEFI, which the check `end_to_end` stacks on a logical volume. The source is the tag
`v1.13` with its submodules `grub` and `gnu-efi`, each patched with the patch the repository ships
for it, `0001-GRUB-fixes.patch` and `0001-gnu-efi-fixes.patch`, and built with the MinGW gcc of
nixpkgs as `make ARCH=x64 CROSS_COMPILE=x86_64-w64-mingw32-`, serially. Every driver lands in
`lib/efifs`, such as `ext2_x64.efi` and `zfs_x64.efi`. EfiFs is under the GPL version 3 or later,
and the check uses it without shipping it.

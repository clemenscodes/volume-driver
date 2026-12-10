# volume_core_label

The label of an LVM2 physical volume, as `lib/label/label.h` and `lib/format_text/layout.h` of
LVM2 define it. `PhysicalVolumeLabel::try_from` receives the first four sectors of 512 bytes, the
first 2048 bytes of the device, and reads the first sector that starts with `LABELONE`. It refuses
a label that names another sector, whose checksum over the bytes 20 to 511 differs, or whose type
is not `LVM2 001`, and reads the header of the physical volume at the offset of the label: the
identifier, the size of the device, and the two lists of `DiskArea`s, the data areas and the
metadata areas, each an offset and a size in bytes that ends at an offset of zero.

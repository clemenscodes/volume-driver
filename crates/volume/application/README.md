# volume_application

The use cases of the driver and their driven port `disk_reading`, which reads bytes of the parent
device at a byte offset and fails with a `DiskError`, the code of the error of the firmware.

`Disk` holds a port and offers the use cases:

- `try_read_label` reads the first 2048 bytes and yields the `PhysicalVolumeLabel`.
- `try_discover_volumes` reads the label, then the text of the first metadata area whose header
  and text are sound, checks the checksum of the text, reads the volume group, finds the physical
  volume of the label in it, and places every visible logical volume on that physical volume. It
  yields an `Inventory` of the `LinearVolume`s and of the `Refusal`s, the logical volumes that are
  not linear on this physical volume with the error of each, so one refused volume never hides the
  others.
- `try_read_volume` reads bytes of a linear volume at an offset, run by run, and refuses a read
  beyond its end before it reads anything.

`BlockGeometry` turns the size of a volume and the block size of the parent into the last block of
the volume, and a read of blocks into its byte offset, where it refuses a buffer of a partial block
and a read beyond the last block.

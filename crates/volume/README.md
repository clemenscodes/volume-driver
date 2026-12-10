# Volume

The family of the driver `volume_driver_x64.efi`, which reads the label and the metadata of an LVM2
physical volume and exposes its linear logical volumes to the firmware.

| Layer | Crates |
|---|---|
| `core` | `record`, `checksum`, `identifier`, `label`, `metadata_area`, `configuration`, `volume_group` |
| `application` | the use cases of a disk, discovery and reading, and the port `disk_reading` |
| `adapter` | `disk_reading/disk_io`, the port over `EFI_DISK_IO_PROTOCOL` |
| `presentation` | `driver`, the image of UEFI with its driver binding and its child handles |

Every crate besides the presentation is `no_std` with `alloc`, so the host runs their tests and the
firmware runs their code unchanged.

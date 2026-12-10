# volume_core_identifier

The `Identifier` of an LVM2 object, a physical volume, a volume group or a logical volume: 32
printable ASCII characters. The label stores them bare and the metadata text with six hyphens, so
`TryFrom` accepts both forms and ignores every hyphen. `Display` writes the form of the metadata,
`Lw4vPh-m1d0-xN3d-GkTq-7yZ2-cRb8-sAe5Fu`, which is also the data of the device path of a volume.

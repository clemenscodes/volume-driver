# volume_core_checksum

The `Checksum` of LVM2: the reflected CRC-32 of the polynomial `0xedb88320`, started at
`0xf597a6cf` and without a final inversion, as `calc_crc` of `lib/misc/crc.c` computes it.
`Checksum::from(&[u8])` computes it over bytes, `extension` continues it over further bytes, which
a metadata text that wraps around its area needs, and `Checksum::from(u32)` is a stored value.

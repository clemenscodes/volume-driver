# volume_core_record

A `Record` is a slice of bytes read from a disk, such as a sector, and reads fields of it in
little endian order: `try_u32`, `try_u64` and `try_bytes` at an offset, each an error that names
the offset, the length and the size of the record where the field lies beyond its end.

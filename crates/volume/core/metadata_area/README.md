# volume_core_metadata_area

The header of a metadata area of LVM2, the `mda_header` of `lib/format_text/layout.h`.
`Header::try_from` receives its sector of 512 bytes and refuses a header whose checksum over the
bytes 4 to 511 differs, without the magic ` LVM2 x[5A%r0N*>`, of a version other than 1, or of an
area smaller than its header. Its `TextLocation`s, the `raw_locn` list, end at an offset of zero,
and `maybe_text_location` is the first of them where LVM2 does not mark it ignored.

`try_text_spans` yields where the text lies in the area as `Span`s relative to the start of the
area: one span, or two where the text passes the end of the area and continues behind the header
sector, at the byte 512, as LVM2 writes a text that wraps around.

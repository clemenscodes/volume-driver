# volume_core_volume_group

The volume group of the metadata text and the mapping of a logical volume onto a disk.

`VolumeGroup::try_from` reads the first section of the root, as LVM2 writes one volume group per
text: its `extent_size` in sectors, its physical volumes with their `id`, `pe_start` and
`pe_count`, and its logical volumes with their `id`, their `Visibility` from the flag `VISIBLE` of
`status`, and every section whose name starts with `segment`. A segment keeps its `start_extent`,
`extent_count` and `SegmentLayout`: `Linear` for the type `striped` with one stripe, its physical
volume and its first extent from `stripes = ["pv0", 4]`, `Striped` for several stripes, and
`Foreign` for every other type, such as `raid1` or `thin`.

`LinearVolume::try_from` places a logical volume on one physical volume. It sorts the segments by
their first extent, refuses a gap between them, a segment of another layout, a segment on another
physical volume and a segment beyond the extents of its physical volume, each as an error of its
own, and keeps one `Run` of bytes per segment: where it starts in the volume, where on the
physical volume, and its length. `maybe_mapping` yields for an offset of the volume where on the
physical volume it lies and how many bytes follow there contiguously.

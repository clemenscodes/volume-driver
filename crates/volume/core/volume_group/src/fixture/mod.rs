use alloc::boxed::Box;

use volume_core_configuration::section::Section;

use crate::volume_group::VolumeGroup;

pub const METADATA_TEXT: &str = r#"firmware {
id = "Qm2Xc7-Lp4R-tY8u-Vb3N-k9Zs-Wd6F-hJ1aGe"
seqno = 7
extent_size = 8192
physical_volumes {
pv0 {
id = "Lw4vPh-m1d0-xN3d-GkTq-7yZ2-cRb8-sAe5Fu"
device = "/dev/vda2"
pe_start = 2048
pe_count = 11
}
pv1 {
id = "Tg5hNs-2kWq-Pz8x-Lr4v-Cy6m-Bd3e-Fj7uHa"
pe_start = 2048
pe_count = 11
}
}
logical_volumes {
boot {
id = "Ne8rTz-4bVc-Hs2m-Qw6k-Lp9x-Dy3f-Ga7uJo"
status = ["READ", "WRITE", "VISIBLE"]
segment_count = 2
segment1 {
start_extent = 0
extent_count = 5
type = "striped"
stripe_count = 1	# linear
stripes = [
"pv0", 4
]
}
segment2 {
start_extent = 5
extent_count = 4
type = "striped"
stripe_count = 1
stripes = [
"pv0", 0
]
}
}
mirror {
id = "Pk3wLm-7nBv-Xc5z-Rt2q-Hy8s-Jd4g-Fe6aUi"
status = ["READ", "WRITE", "VISIBLE"]
segment1 {
start_extent = 0
extent_count = 1
type = "raid1"
raids = ["mirror_rmeta_0", "mirror_rimage_0"]
}
}
spread {
id = "Zx9cVb-3nMq-Wl5k-Jr7t-Ps2d-Fg8h-Ky4eTo"
status = ["READ", "WRITE", "VISIBLE"]
segment1 {
start_extent = 0
extent_count = 2
type = "striped"
stripe_count = 1
stripes = ["pv1", 0]
}
}
striped {
id = "Rb6nKa-8mVx-Cq2w-Ez4t-Ly7u-Hi3o-Pg5sDf"
status = ["READ", "WRITE", "VISIBLE"]
segment1 {
start_extent = 0
extent_count = 2
type = "striped"
stripe_count = 2
stripe_size = 128
stripes = ["pv0", 9, "pv1", 9]
}
}
gap {
id = "Wv2cXe-5rTy-Bn8m-Kj3h-Gf6d-Sa9q-Zl4pOi"
status = ["READ", "WRITE"]
segment1 {
start_extent = 0
extent_count = 1
type = "striped"
stripe_count = 1
stripes = ["pv0", 9]
}
segment2 {
start_extent = 2
extent_count = 1
type = "striped"
stripe_count = 1
stripes = ["pv0", 10]
}
}
}
}
contents = "Text Format Volume Group"
version = 1
"#;

pub fn volume_group() -> Result<VolumeGroup, Box<dyn core::error::Error>> {
    let root = Section::try_from(METADATA_TEXT)?;
    let volume_group = VolumeGroup::try_from(&root)?;
    Ok(volume_group)
}

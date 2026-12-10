use alloc::vec;
use alloc::vec::Vec;

use volume_core_checksum::checksum::Checksum;

use crate::disk_error::DiskError;
use crate::port::disk_reading::DiskReading;

pub const IDENTIFIER: &[u8] = b"Lw4vPhm1d0xN3dGkTq7yZ2cRb8sAe5Fu";
pub const EXTENT_SIZE: u64 = 4096;
pub const AREA_START: usize = 4096;
pub const AREA_SIZE: usize = 1_048_576 - 4096;
pub const TEXT_OFFSET: usize = AREA_SIZE - 100;

const DATA_START: usize = 1_048_576;
const EXTENT_COUNT: u8 = 16;
const EXTENT_BYTES: usize = 4096;
const OUTSIDE_ERROR: usize = 0x8000_0000_0000_0002;

pub const METADATA_TEXT: &str = r#"firmware {
id = "Qm2Xc7-Lp4R-tY8u-Vb3N-k9Zs-Wd6F-hJ1aGe"
seqno = 3
extent_size = 8
physical_volumes {
pv0 {
id = "Lw4vPh-m1d0-xN3d-GkTq-7yZ2-cRb8-sAe5Fu"
pe_start = 2048
pe_count = 16
}
}
logical_volumes {
boot {
id = "Ne8rTz-4bVc-Hs2m-Qw6k-Lp9x-Dy3f-Ga7uJo"
status = ["READ", "WRITE", "VISIBLE"]
segment1 {
start_extent = 0
extent_count = 2
type = "striped"
stripe_count = 1
stripes = ["pv0", 4]
}
segment2 {
start_extent = 2
extent_count = 1
type = "striped"
stripe_count = 1
stripes = ["pv0", 0]
}
}
hidden {
id = "Wv2cXe-5rTy-Bn8m-Kj3h-Gf6d-Sa9q-Zl4pOi"
status = ["READ", "WRITE"]
segment1 {
start_extent = 0
extent_count = 1
type = "striped"
stripe_count = 1
stripes = ["pv0", 8]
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
}
}
contents = "Text Format Volume Group"
"#;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DiskImage {
    bytes: Vec<u8>,
}

impl From<&[u8]> for DiskImage {
    fn from(identifier: &[u8]) -> Self {
        let mut bytes = vec![0u8; DATA_START + usize::from(EXTENT_COUNT) * EXTENT_BYTES];
        let mut text: Vec<u8> = METADATA_TEXT.as_bytes().to_vec();
        text.push(0);
        let label = &mut bytes[512..1024];
        label[..8].copy_from_slice(b"LABELONE");
        label[8..16].copy_from_slice(&1u64.to_le_bytes());
        label[20..24].copy_from_slice(&32u32.to_le_bytes());
        label[24..32].copy_from_slice(b"LVM2 001");
        label[32..64].copy_from_slice(identifier);
        label[72..80].copy_from_slice(&(DATA_START as u64).to_le_bytes());
        label[104..112].copy_from_slice(&(AREA_START as u64).to_le_bytes());
        label[112..120].copy_from_slice(&(AREA_SIZE as u64).to_le_bytes());
        let label_checksum = Checksum::from(&label[20..]);
        label[16..20].copy_from_slice(&label_checksum.value().to_le_bytes());
        let header = &mut bytes[AREA_START..AREA_START + 512];
        header[4..20].copy_from_slice(b" LVM2 x[5A%r0N*>");
        header[20..24].copy_from_slice(&1u32.to_le_bytes());
        header[24..32].copy_from_slice(&(AREA_START as u64).to_le_bytes());
        header[32..40].copy_from_slice(&(AREA_SIZE as u64).to_le_bytes());
        header[40..48].copy_from_slice(&(TEXT_OFFSET as u64).to_le_bytes());
        header[48..56].copy_from_slice(&(text.len() as u64).to_le_bytes());
        let text_checksum = Checksum::from(text.as_slice());
        header[56..60].copy_from_slice(&text_checksum.value().to_le_bytes());
        let header_checksum = Checksum::from(&header[4..]);
        header[..4].copy_from_slice(&header_checksum.value().to_le_bytes());
        let first_length = AREA_SIZE - TEXT_OFFSET;
        let first_start = AREA_START + TEXT_OFFSET;
        bytes[first_start..first_start + first_length].copy_from_slice(&text[..first_length]);
        let second_start = AREA_START + 512;
        let second_length = text.len() - first_length;
        bytes[second_start..second_start + second_length].copy_from_slice(&text[first_length..]);
        for extent in 0..EXTENT_COUNT {
            let start = DATA_START + usize::from(extent) * EXTENT_BYTES;
            bytes[start..start + EXTENT_BYTES].fill(extent);
        }
        Self { bytes }
    }
}

impl DiskImage {
    pub fn flip(&mut self, offset: usize) {
        self.bytes[offset] ^= 1;
    }
}

impl DiskReading for DiskImage {
    fn try_read_disk(&self, offset: u64, buffer: &mut [u8]) -> Result<(), DiskError> {
        let start = usize::try_from(offset).map_err(|_| DiskError::from(OUTSIDE_ERROR))?;
        let end = start + buffer.len();
        let source = self
            .bytes
            .get(start..end)
            .ok_or(DiskError::from(OUTSIDE_ERROR))?;
        buffer.copy_from_slice(source);
        Ok(())
    }
}

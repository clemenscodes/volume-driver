pub mod parts;

use alloc::format;
use alloc::vec::Vec;

use parts::VolumePathParts;
use r_efi::efi;
use r_efi::protocols::device_path;

pub const VENDOR_GUID: efi::Guid = efi::Guid::from_fields(
    0xbf9a_dcd7,
    0x9cf2,
    0x4f67,
    0x97,
    0x4b,
    &[0x81, 0x7e, 0xfe, 0xe3, 0x6b, 0xb6],
);

const VENDOR_SUBTYPE: u8 = 0x03;
const HEADER_SIZE: usize = 4;
const END_NODE: [u8; 4] = [
    device_path::TYPE_END,
    device_path::End::SUBTYPE_ENTIRE,
    4,
    0,
];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VolumePath {
    bytes: Vec<u8>,
}

impl TryFrom<VolumePathParts<'_>> for VolumePath {
    type Error = efi::Status;

    fn try_from(parts: VolumePathParts<'_>) -> Result<Self, Self::Error> {
        let VolumePathParts {
            parent_nodes,
            identifier,
        } = parts;
        let text = format!("{identifier}");
        let data = text.as_bytes();
        let guid = VENDOR_GUID;
        let guid_bytes = guid.as_bytes();
        let node_size = HEADER_SIZE + guid_bytes.len() + data.len();
        let node_length = u16::try_from(node_size).map_err(|_| efi::Status::BAD_BUFFER_SIZE)?;
        let mut bytes = Vec::with_capacity(parent_nodes.len() + node_size + END_NODE.len());
        bytes.extend_from_slice(parent_nodes);
        bytes.push(device_path::TYPE_MEDIA);
        bytes.push(VENDOR_SUBTYPE);
        bytes.extend_from_slice(&node_length.to_le_bytes());
        bytes.extend_from_slice(guid_bytes);
        bytes.extend_from_slice(data);
        bytes.extend_from_slice(&END_NODE);
        Ok(Self { bytes })
    }
}

impl VolumePath {
    pub fn parent_nodes<'path>(parent: *const device_path::Protocol) -> &'path [u8] {
        let start = parent.cast::<u8>();
        let mut length = 0usize;
        loop {
            let node = unsafe { &*start.add(length).cast::<device_path::Protocol>() };
            let node_size = usize::from(u16::from_le_bytes(node.length));
            if node.r#type == device_path::TYPE_END || node_size < HEADER_SIZE {
                return unsafe { core::slice::from_raw_parts(start, length) };
            }
            length += node_size;
        }
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.bytes.as_mut_ptr()
    }
}

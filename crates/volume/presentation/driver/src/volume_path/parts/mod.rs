use volume_core_identifier::identifier::Identifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct VolumePathParts<'path> {
    pub parent_nodes: &'path [u8],
    pub identifier: &'path Identifier,
}

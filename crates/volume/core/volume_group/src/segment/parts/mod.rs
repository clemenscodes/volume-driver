use crate::segment_layout::SegmentLayout;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SegmentParts {
    pub start_extent: u64,
    pub extent_count: u64,
    pub layout: SegmentLayout,
}

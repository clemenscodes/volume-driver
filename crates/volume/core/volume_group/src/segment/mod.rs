pub mod parts;

use parts::SegmentParts;

use crate::segment_layout::SegmentLayout;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Segment {
    start_extent: u64,
    extent_count: u64,
    layout: SegmentLayout,
}

impl From<SegmentParts> for Segment {
    fn from(parts: SegmentParts) -> Self {
        let SegmentParts {
            start_extent,
            extent_count,
            layout,
        } = parts;
        Self {
            start_extent,
            extent_count,
            layout,
        }
    }
}

impl Segment {
    #[must_use]
    pub fn start_extent(&self) -> u64 {
        self.start_extent
    }

    #[must_use]
    pub fn extent_count(&self) -> u64 {
        self.extent_count
    }

    #[must_use]
    pub fn layout(&self) -> &SegmentLayout {
        &self.layout
    }
}

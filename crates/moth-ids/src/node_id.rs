#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

impl NodeId {
    pub const NONE: Self = Self(0);

    pub const fn new(raw: u32) -> Option<Self> {
        if raw == Self::NONE.0 {
            None
        } else {
            Some(Self(raw))
        }
    }

    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u32 {
        self.0
    }

    pub const fn is_none(self) -> bool {
        self.0 == Self::NONE.0
    }
}

impl From<NodeId> for u32 {
    fn from(id: NodeId) -> Self {
        id.raw()
    }
}

impl From<u32> for NodeId {
    fn from(raw: u32) -> Self {
        Self::from_raw(raw)
    }
}

#[cfg(test)]
mod test {
    use core::hash::{Hash, Hasher};
    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::node_id::NodeId;

    #[test]
    fn none_raw_is_zero() {
        assert_eq!(NodeId::NONE.raw(), 0);
    }

    #[test]
    fn is_none_true_for_none() {
        assert!(NodeId::NONE.is_none());
    }

    #[test]
    fn is_none_false_for_valid() {
        assert!(!NodeId::from_raw(1).is_none());
        assert!(!NodeId::from_raw(u32::MAX).is_none());
    }

    #[test]
    fn new_zero_is_none() {
        assert_eq!(NodeId::new(0), None);
    }

    #[test]
    fn new_valid_contains() {
        assert_eq!(NodeId::new(1).map(NodeId::raw), Some(1));
        assert_eq!(NodeId::new(u32::MAX).map(NodeId::raw), Some(u32::MAX));
    }

    #[test]
    fn from_raw_zero_is_none() {
        assert_eq!(NodeId::from_raw(0), NodeId::NONE);
    }

    #[test]
    fn from_raw_valid_with_raw() {
        assert_eq!(NodeId::from_raw(0), NodeId(0));
        assert_eq!(NodeId::from_raw(1), NodeId(1));
        assert_eq!(NodeId::from_raw(u32::MAX), NodeId(u32::MAX));
    }

    #[test]
    fn from_u32_zero_is_none() {
        assert_eq!(NodeId::from(0), NodeId::NONE);
    }

    #[test]
    fn from_u32_valid_value() {
        assert_eq!(NodeId::from(1).raw(), 1);
        assert_eq!(NodeId::from(u32::MAX).raw(), u32::MAX);
    }

    #[test]
    fn into_u32_returns_raw_value() {
        assert_eq!(u32::from(NodeId::NONE), 0);
        assert_eq!(u32::from(NodeId::from_raw(1)), 1);
        assert_eq!(u32::from(NodeId::from_raw(u32::MAX)), u32::MAX);
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(NodeId::from_raw(1), NodeId::from_raw(1));
    }

    #[test]
    fn ne_distinguishes_different_ids() {
        assert_ne!(NodeId::from_raw(1), NodeId::from_raw(2));
    }

    #[test]
    fn hash_differs_for_different_ids() {
        let mut h1 = RecordingHasher(0);
        NodeId::from_raw(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        NodeId::from_raw(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_id() {
        let mut buf = [0u8; 32];
        assert_ne!(debug_to_slice(NodeId::from_raw(1), &mut buf), "");
    }
}

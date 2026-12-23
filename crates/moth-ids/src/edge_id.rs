#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EdgeId(u32);

impl EdgeId {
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

impl From<EdgeId> for u32 {
    fn from(id: EdgeId) -> Self {
        id.raw()
    }
}

impl From<u32> for EdgeId {
    fn from(raw: u32) -> Self {
        Self::from_raw(raw)
    }
}

#[cfg(test)]
mod test {
    use core::hash::{Hash, Hasher};
    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::edge_id::EdgeId;

    #[test]
    fn none_raw_is_zero() {
        assert_eq!(EdgeId::NONE.raw(), 0);
    }

    #[test]
    fn is_none_true_for_none() {
        assert!(EdgeId::NONE.is_none());
    }

    #[test]
    fn is_none_false_for_valid() {
        assert!(!EdgeId::from_raw(1).is_none());
        assert!(!EdgeId::from_raw(u32::MAX).is_none());
    }

    #[test]
    fn new_zero_is_none() {
        assert_eq!(EdgeId::new(0), None);
    }

    #[test]
    fn new_valid_contains() {
        assert_eq!(EdgeId::new(1).map(EdgeId::raw), Some(1));
        assert_eq!(EdgeId::new(u32::MAX).map(EdgeId::raw), Some(u32::MAX));
    }

    #[test]
    fn from_raw_zero_is_none() {
        assert_eq!(EdgeId::from_raw(0), EdgeId::NONE);
    }

    #[test]
    fn from_raw_valid_with_raw() {
        assert_eq!(EdgeId::from_raw(0), EdgeId(0));
        assert_eq!(EdgeId::from_raw(1), EdgeId(1));
        assert_eq!(EdgeId::from_raw(u32::MAX), EdgeId(u32::MAX));
    }

    #[test]
    fn from_u32_zero_is_none() {
        assert_eq!(EdgeId::from(0), EdgeId::NONE);
    }

    #[test]
    fn from_u32_valid_value() {
        assert_eq!(EdgeId::from(1).raw(), 1);
        assert_eq!(EdgeId::from(u32::MAX).raw(), u32::MAX);
    }

    #[test]
    fn into_u32_returns_raw_value() {
        assert_eq!(u32::from(EdgeId::NONE), 0);
        assert_eq!(u32::from(EdgeId::from_raw(1)), 1);
        assert_eq!(u32::from(EdgeId::from_raw(u32::MAX)), u32::MAX);
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(EdgeId::from_raw(1), EdgeId::from_raw(1));
    }

    #[test]
    fn ne_distinguishes_different_ids() {
        assert_ne!(EdgeId::from_raw(1), EdgeId::from_raw(2));
    }

    #[test]
    fn hash_differs_for_different_ids() {
        let mut h1 = RecordingHasher(0);
        EdgeId::from_raw(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        EdgeId::from_raw(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_id() {
        let mut buf = [0u8; 32];
        assert_ne!(debug_to_slice(EdgeId::from_raw(1), &mut buf), "");
    }
}

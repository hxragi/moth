#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Uncertainty(u16);

impl Uncertainty {
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u16 {
        self.0
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl From<u16> for Uncertainty {
    fn from(raw: u16) -> Self {
        Self::from_raw(raw)
    }
}

impl From<Uncertainty> for u16 {
    fn from(uncertainty: Uncertainty) -> Self {
        uncertainty.raw()
    }
}

#[cfg(test)]
mod tests {
    use crate::uncertainty::Uncertainty;

    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    fn unc(value: u16) -> Uncertainty {
        Uncertainty(value)
    }

    #[test]
    fn value_from_raw() {
        assert_eq!(Uncertainty::from_raw(1), unc(1));
        assert_eq!(Uncertainty::from_raw(0), unc(0));
        assert_eq!(Uncertainty::from_raw(42), unc(42));
        assert_eq!(Uncertainty::from_raw(u16::MAX), unc(u16::MAX));
    }

    #[test]
    fn value_raw() {
        assert_eq!(Uncertainty::raw(unc(0)), 0);
        assert_eq!(Uncertainty::raw(unc(1)), 1);
        assert_eq!(Uncertainty::raw(unc(42)), 42);
        assert_eq!(Uncertainty::raw(unc(u16::MAX)), u16::MAX);
    }

    #[test]
    fn zero_value_is_zero() {
        assert!(Uncertainty::is_zero(unc(0)));
    }

    #[test]
    fn not_zero_value_is_zero() {
        assert!(!Uncertainty::is_zero(unc(1)));
        assert!(!Uncertainty::is_zero(unc(42)));
        assert!(!Uncertainty::is_zero(unc(u16::MAX)));
    }

    #[test]
    fn value_from_uncertainty_to_u16() {
        assert_eq!(u16::from(unc(0)), 0);
        assert_eq!(u16::from(unc(1)), 1);
        assert_eq!(u16::from(unc(42)), 42);
        assert_eq!(u16::from(unc(u16::MAX)), u16::MAX);
    }

    #[test]
    fn value_from_u16_to_uncertainty() {
        assert_eq!(Uncertainty::from(0), unc(0));
        assert_eq!(Uncertainty::from(1), unc(1));
        assert_eq!(Uncertainty::from(42), unc(42));
        assert_eq!(Uncertainty::from(u16::MAX), unc(u16::MAX));
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(unc(1), unc(1));
    }

    #[test]
    fn ne_distinguishes_different_uncertainty() {
        assert_ne!(unc(1), unc(2));
    }

    #[test]
    fn copy_preserves_uncertainty() {
        let original = unc(1);
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_uncertainty() {
        let original = unc(1);
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_uncertainty() {
        let mut h1 = RecordingHasher(0);
        unc(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        unc(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(unc(1), &mut buf), "");
    }
}

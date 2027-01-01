#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mlh(u16);

impl Mlh {
    const FRAC_BITS: u16 = 8;
    const FRAC_MASK: u16 = (1 << Self::FRAC_BITS) - 1;

    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u16 {
        self.0
    }

    pub const fn from_plies(plies: u8) -> Self {
        Self((plies as u16) << Self::FRAC_BITS)
    }

    pub const fn plies(self) -> u8 {
        (self.0 >> Self::FRAC_BITS) as u8
    }

    pub const fn frac(self) -> u8 {
        (self.0 & Self::FRAC_MASK) as u8
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl From<u16> for Mlh {
    fn from(raw: u16) -> Self {
        Self::from_raw(raw)
    }
}

impl From<Mlh> for u16 {
    fn from(mlh: Mlh) -> Self {
        mlh.raw()
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::mlh::Mlh;

    fn mlh(raw: u16) -> Mlh {
        Mlh(raw)
    }

    #[test]
    fn value_from_raw() {
        assert_eq!(Mlh::from_raw(0), mlh(0));
        assert_eq!(Mlh::from_raw(1), mlh(1));
        assert_eq!(Mlh::from_raw(42), mlh(42));
        assert_eq!(Mlh::from_raw(u16::MAX), mlh(u16::MAX));
    }

    #[test]
    fn value_raw() {
        assert_eq!(Mlh::raw(mlh(0)), 0);
        assert_eq!(Mlh::raw(mlh(1)), 1);
        assert_eq!(Mlh::raw(mlh(42)), 42);
        assert_eq!(Mlh::raw(mlh(u16::MAX)), u16::MAX);
    }

    #[test]
    fn value_from_plies() {
        assert_eq!(Mlh::from_plies(0), mlh(0));
        assert_eq!(Mlh::from_plies(1), mlh(1 << Mlh::FRAC_BITS));
        assert_eq!(Mlh::from_plies(42), mlh(42 << Mlh::FRAC_BITS));
        assert_eq!(
            Mlh::from_plies(u8::MAX),
            mlh((u16::from(u8::MAX)) << Mlh::FRAC_BITS)
        );
    }

    #[test]
    fn value_only_plies() {
        assert_eq!(Mlh::plies(mlh(0)), 0);
        assert_eq!(Mlh::plies(mlh(1 << Mlh::FRAC_BITS)), 1);
        assert_eq!(Mlh::plies(mlh(42 << Mlh::FRAC_BITS)), 42);
        assert_eq!(
            Mlh::plies(mlh((u16::from(u8::MAX)) << Mlh::FRAC_BITS)),
            u8::MAX
        );
    }

    #[test]
    fn value_plies() {
        assert_eq!(Mlh::plies(mlh(72)), 0);
        assert_eq!(Mlh::plies(mlh((1 << Mlh::FRAC_BITS) + 234)), 1);
        assert_eq!(Mlh::plies(mlh((42 << Mlh::FRAC_BITS) + 163)), 42);
        assert_eq!(
            Mlh::plies(mlh(((u16::from(u8::MAX)) << Mlh::FRAC_BITS) + 206)),
            u8::MAX
        );
    }

    #[test]
    fn value_only_frac() {
        assert_eq!(Mlh::frac(mlh(0)), 0);
        assert_eq!(Mlh::frac(mlh(1)), 1);
        assert_eq!(Mlh::frac(mlh(42)), 42);
        assert_eq!(Mlh::frac(mlh(u16::from(u8::MAX))), u8::MAX);
    }

    #[test]
    fn value_frac() {
        assert_eq!(Mlh::frac(mlh(254 << Mlh::FRAC_BITS)), 0);
        assert_eq!(Mlh::frac(mlh(1 + (61 << Mlh::FRAC_BITS))), 1);
        assert_eq!(Mlh::frac(mlh(42 + (182 << Mlh::FRAC_BITS))), 42);
        assert_eq!(
            Mlh::frac(mlh((u16::from(u8::MAX)) + (135 << Mlh::FRAC_BITS))),
            u8::MAX
        );
    }

    #[test]
    fn zero_value_is_zero() {
        assert!(Mlh::is_zero(mlh(0)));
    }

    #[test]
    fn not_zero_value_is_zero() {
        assert!(!Mlh::is_zero(mlh(1)));
        assert!(!Mlh::is_zero(mlh(42)));
        assert!(!Mlh::is_zero(mlh(u16::MAX)));
    }

    #[test]
    fn value_from_mlh_to_u16() {
        assert_eq!(u16::from(mlh(0)), 0);
        assert_eq!(u16::from(mlh(1)), 1);
        assert_eq!(u16::from(mlh(42)), 42);
        assert_eq!(u16::from(mlh(u16::MAX)), u16::MAX);
    }

    #[test]
    fn value_from_u16_to_mlh() {
        assert_eq!(Mlh::from(0), mlh(0));
        assert_eq!(Mlh::from(1), mlh(1));
        assert_eq!(Mlh::from(42), mlh(42));
        assert_eq!(Mlh::from(u16::MAX), mlh(u16::MAX));
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(mlh(1), mlh(1));
    }

    #[test]
    fn ne_distinguishes_different_mlh() {
        assert_ne!(mlh(1), mlh(2));
    }

    #[test]
    fn copy_preserves_mlh() {
        let original = mlh(1);
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_mlh() {
        let original = mlh(1);
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_mlh() {
        let mut h1 = RecordingHasher(0);
        mlh(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        mlh(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(mlh(1), &mut buf), "");
    }
}

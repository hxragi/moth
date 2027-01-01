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
    fn value_from_u16_to_uncertainty() {
        assert_eq!(Mlh::from(0), mlh(0));
        assert_eq!(Mlh::from(1), mlh(1));
        assert_eq!(Mlh::from(42), mlh(42));
        assert_eq!(Mlh::from(u16::MAX), mlh(u16::MAX));
    }
}

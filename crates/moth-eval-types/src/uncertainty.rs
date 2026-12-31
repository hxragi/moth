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
}

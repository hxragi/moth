use crate::{mlh::Mlh, uncertainty::Uncertainty, wdl::Wdl};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct EvalPrior(u64);

impl EvalPrior {
    pub const PRIOR_DRAW_SHIFT: u8 = 16;
    pub const UNCERTAINTY_SHIFT: u8 = 32;
    pub const MLH_SHIFT: u8 = 48;
    pub const MASK: u64 = (1 << 16) - 1;

    pub const fn prior_win(self) -> u16 {
        (self.0 & Self::MASK) as u16
    }

    pub const fn prior_draw(self) -> u16 {
        ((self.0 >> Self::PRIOR_DRAW_SHIFT) & Self::MASK) as u16
    }

    pub const fn prior_loss(self) -> u16 {
        Wdl::SCALE - (self.prior_win() + self.prior_draw())
    }

    pub const fn wdl(self) -> Wdl {
        Wdl::valid_from_wdl(self.prior_win(), self.prior_draw(), self.prior_loss())
    }

    pub const fn uncertainty(self) -> Uncertainty {
        Uncertainty::from_raw(((self.0 >> Self::UNCERTAINTY_SHIFT) & Self::MASK) as u16)
    }

    pub const fn mlh(self) -> Mlh {
        Mlh::from_raw((self.0 >> Self::MLH_SHIFT) as u16)
    }

    #[must_use]
    pub const fn pack(wdl: Wdl, uncertainty: Uncertainty, mlh: Mlh) -> Self {
        Self(
            wdl.win() as u64
                | (wdl.draw() as u64) << Self::PRIOR_DRAW_SHIFT
                | (uncertainty.raw() as u64) << Self::UNCERTAINTY_SHIFT
                | (mlh.raw() as u64) << Self::MLH_SHIFT,
        )
    }

    pub const fn unpack(self) -> (Wdl, Uncertainty, Mlh) {
        (self.wdl(), self.uncertainty(), self.mlh())
    }

    pub const fn from_raw(raw: u64) -> Option<Self> {
        let win = (raw & Self::MASK) as u16;
        let draw = ((raw >> Self::PRIOR_DRAW_SHIFT) & Self::MASK) as u16;
        if win.checked_add(draw).is_some() {
            return Some(Self(raw));
        }
        None
    }

    pub const fn raw(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn flip(self) -> Self {
        Self::pack(self.wdl().flip(), self.uncertainty(), self.mlh())
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::{eval_prior::EvalPrior, mlh::Mlh, uncertainty::Uncertainty, wdl::Wdl};

    fn prior(raw: u64) -> EvalPrior {
        EvalPrior(raw)
    }

    fn wdl(win: u16, draw: u16) -> Wdl {
        Wdl::valid_from_wdl(win, draw, Wdl::SCALE - (win + draw))
    }

    fn unc(value: u16) -> Uncertainty {
        Uncertainty::from_raw(value)
    }

    fn mlh(value: u16) -> Mlh {
        Mlh::from_raw(value)
    }

    #[test]
    fn only_prior_win_value() {
        assert_eq!(EvalPrior::prior_win(prior(0)), 0);
        assert_eq!(EvalPrior::prior_win(prior(1)), 1);
        assert_eq!(EvalPrior::prior_win(prior(42)), 42);
        assert_eq!(EvalPrior::prior_win(prior(u64::from(u16::MAX))), u16::MAX);
    }

    #[test]
    fn prior_win_value() {
        assert_eq!(
            EvalPrior::prior_win(prior(205 << EvalPrior::PRIOR_DRAW_SHIFT)),
            0
        );
        assert_eq!(
            EvalPrior::prior_win(prior(1 + (29 << EvalPrior::UNCERTAINTY_SHIFT))),
            1
        );
        assert_eq!(
            EvalPrior::prior_win(prior(42 + (196 << EvalPrior::MLH_SHIFT))),
            42
        );
        assert_eq!(
            EvalPrior::prior_win(prior(
                u64::from(u16::MAX) + (45 << EvalPrior::PRIOR_DRAW_SHIFT)
            )),
            u16::MAX
        );
    }

    #[test]
    fn only_prior_draw_value() {
        assert_eq!(EvalPrior::prior_draw(prior(0)), 0);
        assert_eq!(
            EvalPrior::prior_draw(prior(1 << EvalPrior::PRIOR_DRAW_SHIFT)),
            1
        );
        assert_eq!(
            EvalPrior::prior_draw(prior(42 << EvalPrior::PRIOR_DRAW_SHIFT)),
            42
        );
        assert_eq!(
            EvalPrior::prior_draw(prior(u64::from(u16::MAX) << EvalPrior::PRIOR_DRAW_SHIFT)),
            u16::MAX
        );
    }

    #[test]
    fn prior_draw_value() {
        assert_eq!(EvalPrior::prior_draw(prior(205)), 0);
        assert_eq!(
            EvalPrior::prior_draw(prior(
                (151 << EvalPrior::MLH_SHIFT) + (1 << EvalPrior::PRIOR_DRAW_SHIFT)
            )),
            1
        );
        assert_eq!(
            EvalPrior::prior_draw(prior(
                (2 << EvalPrior::UNCERTAINTY_SHIFT) + (42 << EvalPrior::PRIOR_DRAW_SHIFT)
            )),
            42
        );
        assert_eq!(
            EvalPrior::prior_draw(prior(
                (72 << EvalPrior::UNCERTAINTY_SHIFT)
                    + (u64::from(u16::MAX) << EvalPrior::PRIOR_DRAW_SHIFT)
            )),
            u16::MAX
        );
    }

    #[test]
    fn prior_loss_value() {
        assert_eq!(
            EvalPrior::prior_loss(prior(9087 + (634 << EvalPrior::PRIOR_DRAW_SHIFT))),
            Wdl::SCALE - (9087 + 634)
        );
        assert_eq!(
            EvalPrior::prior_loss(prior(6465 + (1254 << EvalPrior::PRIOR_DRAW_SHIFT))),
            Wdl::SCALE - (6465 + 1254)
        );
        assert_eq!(
            EvalPrior::prior_loss(prior(8432 + (12348 << EvalPrior::PRIOR_DRAW_SHIFT))),
            Wdl::SCALE - (8432 + 12348)
        );
    }

    #[test]
    fn value_wdl() {
        assert_eq!(
            EvalPrior::wdl(prior(2457 + (29378 << EvalPrior::PRIOR_DRAW_SHIFT))),
            wdl(2457, 29378)
        );
        assert_eq!(
            EvalPrior::wdl(prior(6933 + (53489 << EvalPrior::PRIOR_DRAW_SHIFT))),
            wdl(6933, 53489)
        );
        assert_eq!(
            EvalPrior::wdl(prior(7365 + (23497 << EvalPrior::PRIOR_DRAW_SHIFT))),
            wdl(7365, 23497)
        );
    }

    #[test]
    fn value_uncertainty() {
        assert_eq!(
            EvalPrior::uncertainty(prior(
                (0xF234 << EvalPrior::MLH_SHIFT)
                    | (0xAB76 << EvalPrior::UNCERTAINTY_SHIFT)
                    | 0x63D5
            )),
            unc(0xAB76)
        );
        assert_eq!(
            EvalPrior::uncertainty(prior(
                (0x9D54 << EvalPrior::MLH_SHIFT)
                    | (0xA52E << EvalPrior::UNCERTAINTY_SHIFT)
                    | 0xC862
            )),
            unc(0xA52E)
        );
        assert_eq!(
            EvalPrior::uncertainty(prior(
                (0x50E2 << EvalPrior::MLH_SHIFT)
                    | (0x690A << EvalPrior::UNCERTAINTY_SHIFT)
                    | 0x6DBA
            )),
            unc(0x690A)
        );
    }

    #[test]
    fn value_mlh() {
        assert_eq!(
            EvalPrior::mlh(prior(
                (0xF234 << EvalPrior::MLH_SHIFT)
                    | (0xAB76 << EvalPrior::UNCERTAINTY_SHIFT)
                    | 0x63D5
            )),
            mlh(0xF234)
        );
        assert_eq!(
            EvalPrior::mlh(prior(
                (0x9D54 << EvalPrior::MLH_SHIFT)
                    | (0xA52E << EvalPrior::UNCERTAINTY_SHIFT)
                    | 0xC862
            )),
            mlh(0x9D54)
        );
        assert_eq!(
            EvalPrior::mlh(prior(
                (0x50E2 << EvalPrior::MLH_SHIFT)
                    | (0x690A << EvalPrior::UNCERTAINTY_SHIFT)
                    | 0x6DBA
            )),
            mlh(0x50E2)
        );
    }

    #[test]
    fn value_pack() {
        assert_eq!(
            EvalPrior::pack(wdl(0x1, 0x2), unc(0x3), mlh(0x4)),
            prior(
                0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x4 << EvalPrior::MLH_SHIFT)
            )
        );
        assert_eq!(
            EvalPrior::pack(wdl(0x632, 0x156), unc(0x6345), mlh(0x5163)),
            prior(
                0x632
                    | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x5163 << EvalPrior::MLH_SHIFT)
            )
        );
        assert_eq!(
            EvalPrior::pack(wdl(0xA642, 0x16D6), unc(0x665B), mlh(0x28AE)),
            prior(
                0xA642
                    | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            )
        );
    }

    #[test]
    fn value_unpack() {
        assert_eq!(
            EvalPrior::unpack(prior(
                0xA642
                    | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            )),
            (wdl(0xA642, 0x16D6), unc(0x665B), mlh(0x28AE))
        );
        assert_eq!(
            EvalPrior::unpack(prior(
                0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x4 << EvalPrior::MLH_SHIFT)
            )),
            (wdl(0x1, 0x2), unc(0x3), mlh(0x4))
        );
        assert_eq!(
            EvalPrior::unpack(prior(
                0x632
                    | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x5163 << EvalPrior::MLH_SHIFT)
            )),
            (wdl(0x632, 0x156), unc(0x6345), mlh(0x5163))
        );
    }

    #[test]
    fn valid_value_from_raw() {
        assert_eq!(
            EvalPrior::from_raw(
                0xA642
                    | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            ),
            Some(prior(
                0xA642
                    | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            ))
        );
        assert_eq!(
            EvalPrior::from_raw(
                0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x4 << EvalPrior::MLH_SHIFT)
            ),
            Some(prior(
                0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x4 << EvalPrior::MLH_SHIFT)
            ))
        );
        assert_eq!(
            EvalPrior::from_raw(
                0x632
                    | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x5163 << EvalPrior::MLH_SHIFT)
            ),
            Some(prior(
                0x632
                    | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x5163 << EvalPrior::MLH_SHIFT)
            ))
        );
    }

    #[test]
    fn invalid_value_from_raw() {
        assert_eq!(
            EvalPrior::from_raw(
                0xFFFF
                    | (0x1 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            ),
            None
        );
        assert_eq!(
            EvalPrior::from_raw(
                (0xFFFF - 1)
                    | (2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0xD1612 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0xF6B3 << EvalPrior::MLH_SHIFT)
            ),
            None
        );
        assert_eq!(
            EvalPrior::from_raw(
                (0xFFFF / 2 + 1)
                    | ((0xFFFF / 2 + 1) << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            ),
            None
        );
    }

    #[test]
    fn value_raw() {
        assert_eq!(
            EvalPrior::raw(prior(
                0xA642
                    | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            )),
            0xA642
                | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                | (0x28AE << EvalPrior::MLH_SHIFT)
        );
        assert_eq!(
            EvalPrior::raw(prior(
                0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x4 << EvalPrior::MLH_SHIFT)
            )),
            0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                | (0x4 << EvalPrior::MLH_SHIFT)
        );
        assert_eq!(
            EvalPrior::raw(prior(
                0x632
                    | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x5163 << EvalPrior::MLH_SHIFT)
            )),
            0x632
                | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                | (0x5163 << EvalPrior::MLH_SHIFT)
        );
    }

    #[test]
    fn value_flip() {
        assert_eq!(
            EvalPrior::flip(prior(
                0x1 | (0x2 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x3 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x4 << EvalPrior::MLH_SHIFT)
            )),
            EvalPrior::pack(wdl(0x1, 0x2).flip(), unc(0x3), mlh(0x4))
        );
        assert_eq!(
            EvalPrior::flip(prior(
                0x632
                    | (0x156 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x6345 << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x5163 << EvalPrior::MLH_SHIFT)
            )),
            EvalPrior::pack(wdl(0x632, 0x156).flip(), unc(0x6345), mlh(0x5163)),
        );
        assert_eq!(
            EvalPrior::flip(prior(
                0xA642
                    | (0x16D6 << EvalPrior::PRIOR_DRAW_SHIFT)
                    | (0x665B << EvalPrior::UNCERTAINTY_SHIFT)
                    | (0x28AE << EvalPrior::MLH_SHIFT)
            )),
            EvalPrior::pack(wdl(0xA642, 0x16D6).flip(), unc(0x665B), mlh(0x28AE)),
        );
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(prior(1), prior(1));
    }

    #[test]
    fn ne_distinguishes_different_prior() {
        assert_ne!(prior(1), prior(2));
    }

    #[test]
    fn copy_preserves_prior() {
        let original = prior(1);
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_prior() {
        let original = prior(1);
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_prior() {
        let mut h1 = RecordingHasher(0);
        prior(1).hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        prior(2).hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(prior(1), &mut buf), "");
    }
}

use crate::proven_state::ProvenState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Wdl {
    win: u16,
    draw: u16,
}

impl Wdl {
    pub const SCALE: u16 = u16::MAX;
    pub const WIN: Self = Self {
        win: Self::SCALE,
        draw: 0,
    };
    pub const DRAW: Self = Self {
        win: 0,
        draw: Self::SCALE,
    };
    pub const LOSS: Self = Self { win: 0, draw: 0 };

    pub const fn new(win: u16, draw: u16) -> Option<Self> {
        if win.checked_add(draw).is_some() {
            return Some(Self { win, draw });
        }
        None
    }

    pub const fn from_wdl(win: u16, draw: u16, loss: u16) -> Option<Self> {
        if (win as u32) + (draw as u32) + (loss as u32) == (Self::SCALE as u32) {
            return Some(Self { win, draw });
        }
        None
    }

    /// # Panics
    ///
    /// Panics if `win + draw + loss != Wdl::SCALE` (`65535`).
    /// Prefer [`Self::from_wdl`] if the inputs are not already guaranteed to be valid.
    pub const fn valid_from_wdl(win: u16, draw: u16, loss: u16) -> Self {
        assert!(
            (win as u32) + (draw as u32) + (loss as u32) == (Self::SCALE as u32),
            "win + draw + loss must equal scale"
        );
        Self { win, draw }
    }

    pub const fn from_proven(state: ProvenState) -> Option<Self> {
        state.to_wdl()
    }

    pub const fn win(self) -> u16 {
        self.win
    }

    pub const fn draw(self) -> u16 {
        self.draw
    }

    pub const fn loss(self) -> u16 {
        Self::SCALE - (self.win + self.draw)
    }

    #[must_use]
    pub const fn flip(self) -> Self {
        Self {
            win: self.loss(),
            draw: self.draw,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{proven_state::ProvenState, wdl::Wdl};

    fn wdl(win: u16, draw: u16) -> Wdl {
        Wdl { win, draw }
    }

    #[test]
    fn sum_win_and_draw_below_scale() {
        assert!(Wdl::new(Wdl::SCALE, 0).is_some());
        assert!(Wdl::new(Wdl::SCALE - 1, 1).is_some());
        assert!(Wdl::new(0, 0).is_some());
        assert!(Wdl::new(Wdl::SCALE / 2, Wdl::SCALE / 2).is_some());
        assert!(Wdl::new(42, 52).is_some());
    }

    #[test]
    fn sum_win_and_draw_above_scale() {
        assert!(Wdl::new(Wdl::SCALE, 1).is_none());
        assert!(Wdl::new(Wdl::SCALE, Wdl::SCALE).is_none());
    }

    #[test]
    fn sum_win_and_draw_and_loss_equal_scale_in_from_wdl() {
        assert_eq!(Wdl::from_wdl(0, 0, Wdl::SCALE), Some(wdl(0, 0)));
        assert_eq!(Wdl::from_wdl(0, Wdl::SCALE, 0), Some(wdl(0, Wdl::SCALE)));
        assert_eq!(Wdl::from_wdl(Wdl::SCALE, 0, 0), Some(wdl(Wdl::SCALE, 0)));
        assert_eq!(
            Wdl::from_wdl(42, 52, Wdl::SCALE - (42 + 52)),
            Some(wdl(42, 52))
        );
        assert_eq!(
            Wdl::from_wdl(42, Wdl::SCALE - (42 + 52), 52),
            Some(wdl(42, Wdl::SCALE - (42 + 52)))
        );
        assert_eq!(
            Wdl::from_wdl(Wdl::SCALE - (42 + 52), 42, 52),
            Some(wdl(Wdl::SCALE - (42 + 52), 42))
        );
    }

    #[test]
    fn sum_win_and_draw_and_loss_not_equal_scale_in_from_wdl() {
        assert!(Wdl::from_wdl(0, 1, Wdl::SCALE).is_none());
        assert!(Wdl::from_wdl(Wdl::SCALE - 2, 2, 1).is_none());
        assert!(Wdl::from_wdl(Wdl::SCALE, Wdl::SCALE, Wdl::SCALE).is_none());
        assert!(Wdl::from_wdl(Wdl::SCALE / 2, Wdl::SCALE / 2, 2).is_none());
    }

    #[test]
    fn sum_win_and_draw_and_loss_equal_scale_in_valid_from_wdl() {
        assert_eq!(Wdl::valid_from_wdl(0, 0, Wdl::SCALE), wdl(0, 0));
        assert_eq!(Wdl::valid_from_wdl(0, Wdl::SCALE, 0), wdl(0, Wdl::SCALE));
        assert_eq!(Wdl::valid_from_wdl(Wdl::SCALE, 0, 0), wdl(Wdl::SCALE, 0));
        assert_eq!(
            Wdl::valid_from_wdl(42, 52, Wdl::SCALE - (42 + 52)),
            wdl(42, 52)
        );
        assert_eq!(
            Wdl::valid_from_wdl(42, Wdl::SCALE - (42 + 52), 52),
            wdl(42, Wdl::SCALE - (42 + 52))
        );
        assert_eq!(
            Wdl::valid_from_wdl(Wdl::SCALE - (42 + 52), 42, 52),
            wdl(Wdl::SCALE - (42 + 52), 42)
        );
    }

    #[test]
    #[should_panic(expected = "win + draw + loss must equal scale")]
    fn sum_win_and_draw_and_loss_not_equal_scale_in_valid_from_wdl() {
        Wdl::valid_from_wdl(Wdl::SCALE - 1, 1, 1);
    }

    #[test]
    fn all_proven_value_in_to_wdl() {
        assert_eq!(Wdl::from_proven(ProvenState::Unknown), None);
        assert_eq!(Wdl::from_proven(ProvenState::ProvenWin), Some(Wdl::WIN));
        assert_eq!(Wdl::from_proven(ProvenState::ProvenDraw), Some(Wdl::DRAW));
        assert_eq!(Wdl::from_proven(ProvenState::ProvenLoss), Some(Wdl::LOSS));
    }

    #[test]
    fn get_win() {
        assert_eq!(wdl(0, 0).win(), 0);
        assert_eq!(wdl(0, Wdl::SCALE).win(), 0);
        assert_eq!(wdl(Wdl::SCALE, 0).win(), Wdl::SCALE);
        assert_eq!(wdl(42, 52).win(), 42);
    }

    #[test]
    fn get_draw() {
        assert_eq!(wdl(0, 0).draw(), 0);
        assert_eq!(wdl(0, Wdl::SCALE).draw(), Wdl::SCALE);
        assert_eq!(wdl(Wdl::SCALE, 0).draw(), 0);
        assert_eq!(wdl(42, 52).draw(), 52);
    }

    #[test]
    fn get_loss() {
        assert_eq!(wdl(0, 0).loss(), Wdl::SCALE);
        assert_eq!(wdl(0, Wdl::SCALE).loss(), 0);
        assert_eq!(wdl(u16::MAX, 0).loss(), 0);
        assert_eq!(wdl(42, 52).loss(), Wdl::SCALE - (52 + 42));
    }

    #[test]
    fn value_flip_is_self_inverse() {
        let a = wdl(0, 0);
        assert_eq!(a.flip().flip(), a);
        let b = wdl(0, Wdl::SCALE);
        assert_eq!(b.flip().flip(), b);
        let c = wdl(Wdl::SCALE, 0);
        assert_eq!(c.flip().flip(), c);
        let d = wdl(42, 52);
        assert_eq!(d.flip().flip(), d);
    }

    #[test]
    fn value_flip() {
        let a = wdl(0, 0);
        let a_flip = wdl(Wdl::SCALE, 0);
        assert_eq!(a.flip(), a_flip);
        let b = wdl(0, Wdl::SCALE);
        let b_flip = wdl(0, Wdl::SCALE);
        assert_eq!(b.flip(), b_flip);
        let c = wdl(Wdl::SCALE, 0);
        let c_flip = wdl(0, 0);
        assert_eq!(c.flip(), c_flip);
        let d = wdl(42, 52);
        let d_flip = wdl(Wdl::SCALE - (42 + 52), 52);
        assert_eq!(d.flip(), d_flip);
    }
}

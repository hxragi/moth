use crate::wdl::Wdl;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProvenState {
    Unknown = 0,
    ProvenWin = 1,
    ProvenDraw = 2,
    ProvenLoss = 3,
}

impl ProvenState {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(ProvenState::Unknown),
            1 => Some(ProvenState::ProvenWin),
            2 => Some(ProvenState::ProvenDraw),
            3 => Some(ProvenState::ProvenLoss),
            _ => None,
        }
    }

    pub const fn to_u8(self) -> u8 {
        self as u8
    }

    pub const fn to_wdl(self) -> Option<Wdl> {
        match self {
            ProvenState::ProvenWin => Some(Wdl::WIN),
            ProvenState::ProvenDraw => Some(Wdl::DRAW),
            ProvenState::ProvenLoss => Some(Wdl::LOSS),
            ProvenState::Unknown => None,
        }
    }

    #[must_use]
    pub const fn flip(self) -> Self {
        match self {
            ProvenState::ProvenWin => ProvenState::ProvenLoss,
            ProvenState::ProvenLoss => ProvenState::ProvenWin,
            ProvenState::ProvenDraw | ProvenState::Unknown => self,
        }
    }

    pub const fn is_unknown(self) -> bool {
        matches!(self, ProvenState::Unknown)
    }

    pub const fn is_proven(self) -> bool {
        !self.is_unknown()
    }

    pub const fn is_win(self) -> bool {
        matches!(self, ProvenState::ProvenWin)
    }

    pub const fn is_loss(self) -> bool {
        matches!(self, ProvenState::ProvenLoss)
    }

    pub const fn is_draw(self) -> bool {
        matches!(self, ProvenState::ProvenDraw)
    }
}

impl From<ProvenState> for u8 {
    fn from(state: ProvenState) -> Self {
        state.to_u8()
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use moth_test_utils::{fmt_utils::debug_to_slice, hash_utils::RecordingHasher};

    use crate::{proven_state::ProvenState, wdl::Wdl};

    #[test]
    fn valid_value_in_from_u8() {
        assert_eq!(ProvenState::from_u8(0), Some(ProvenState::Unknown));
        assert_eq!(ProvenState::from_u8(1), Some(ProvenState::ProvenWin));
        assert_eq!(ProvenState::from_u8(2), Some(ProvenState::ProvenDraw));
        assert_eq!(ProvenState::from_u8(3), Some(ProvenState::ProvenLoss));
    }

    #[test]
    fn invalid_value_in_from_u8() {
        assert_eq!(ProvenState::from_u8(42), None);
        assert_eq!(ProvenState::from_u8(u8::MAX), None);
    }

    #[test]
    fn all_value_in_to_u8() {
        assert_eq!(ProvenState::to_u8(ProvenState::Unknown), 0);
        assert_eq!(ProvenState::to_u8(ProvenState::ProvenWin), 1);
        assert_eq!(ProvenState::to_u8(ProvenState::ProvenDraw), 2);
        assert_eq!(ProvenState::to_u8(ProvenState::ProvenLoss), 3);
    }

    #[test]
    fn all_value_in_to_wdl() {
        assert_eq!(ProvenState::to_wdl(ProvenState::Unknown), None);
        assert_eq!(ProvenState::to_wdl(ProvenState::ProvenWin), Some(Wdl::WIN));
        assert_eq!(
            ProvenState::to_wdl(ProvenState::ProvenDraw),
            Some(Wdl::DRAW)
        );
        assert_eq!(
            ProvenState::to_wdl(ProvenState::ProvenLoss),
            Some(Wdl::LOSS)
        );
    }

    #[test]
    fn all_value_flip() {
        assert_eq!(
            ProvenState::flip(ProvenState::Unknown),
            ProvenState::Unknown
        );
        assert_eq!(
            ProvenState::flip(ProvenState::ProvenDraw),
            ProvenState::ProvenDraw
        );
        assert_eq!(
            ProvenState::flip(ProvenState::ProvenWin),
            ProvenState::ProvenLoss
        );
        assert_eq!(
            ProvenState::flip(ProvenState::ProvenLoss),
            ProvenState::ProvenWin
        );
    }

    #[test]
    fn proven_value_in_is_unknown() {
        assert!(!ProvenState::is_unknown(ProvenState::ProvenWin));
        assert!(!ProvenState::is_unknown(ProvenState::ProvenDraw));
        assert!(!ProvenState::is_unknown(ProvenState::ProvenLoss));
    }

    #[test]
    fn unknown_value_in_is_unknown() {
        assert!(ProvenState::is_unknown(ProvenState::Unknown));
    }

    #[test]
    fn proven_value_in_is_proven() {
        assert!(ProvenState::is_proven(ProvenState::ProvenWin));
        assert!(ProvenState::is_proven(ProvenState::ProvenDraw));
        assert!(ProvenState::is_proven(ProvenState::ProvenLoss));
    }

    #[test]
    fn unknown_value_in_is_proven() {
        assert!(!ProvenState::is_proven(ProvenState::Unknown));
    }

    #[test]
    fn unwin_value_in_is_win() {
        assert!(!ProvenState::is_win(ProvenState::Unknown));
        assert!(!ProvenState::is_win(ProvenState::ProvenDraw));
        assert!(!ProvenState::is_win(ProvenState::ProvenLoss));
    }

    #[test]
    fn win_value_in_is_win() {
        assert!(ProvenState::is_win(ProvenState::ProvenWin));
    }

    #[test]
    fn unloss_value_in_is_loss() {
        assert!(!ProvenState::is_loss(ProvenState::Unknown));
        assert!(!ProvenState::is_loss(ProvenState::ProvenDraw));
        assert!(!ProvenState::is_loss(ProvenState::ProvenWin));
    }

    #[test]
    fn loss_value_in_is_loss() {
        assert!(ProvenState::is_loss(ProvenState::ProvenLoss));
    }

    #[test]
    fn undraw_value_in_is_draw() {
        assert!(!ProvenState::is_draw(ProvenState::Unknown));
        assert!(!ProvenState::is_draw(ProvenState::ProvenWin));
        assert!(!ProvenState::is_draw(ProvenState::ProvenLoss));
    }

    #[test]
    fn draw_value_in_is_draw() {
        assert!(ProvenState::is_draw(ProvenState::ProvenDraw));
    }

    #[test]
    fn into_u8_return_all_value() {
        assert_eq!(u8::from(ProvenState::Unknown), 0);
        assert_eq!(u8::from(ProvenState::ProvenWin), 1);
        assert_eq!(u8::from(ProvenState::ProvenDraw), 2);
        assert_eq!(u8::from(ProvenState::ProvenLoss), 3);
    }

    #[test]
    fn eq_is_reflexive() {
        assert_eq!(ProvenState::ProvenWin, ProvenState::ProvenWin);
    }

    #[test]
    fn ne_distinguishes_different_proven() {
        assert_ne!(ProvenState::ProvenWin, ProvenState::ProvenLoss);
    }

    #[test]
    fn copy_preserves_proven() {
        let original = ProvenState::ProvenDraw;
        let copied = original;
        assert_eq!(copied, original);
    }

    #[test]
    fn clone_preserves_proven() {
        let original = ProvenState::ProvenDraw;
        #[allow(clippy::clone_on_copy)]
        let cloned = original.clone();
        assert_eq!(cloned, original);
    }

    #[test]
    fn hash_differs_for_different_proven() {
        let mut h1 = RecordingHasher(0);
        ProvenState::ProvenWin.hash(&mut h1);

        let mut h2 = RecordingHasher(0);
        ProvenState::ProvenLoss.hash(&mut h2);

        assert_ne!(h1.finish(), h2.finish());
    }

    #[test]
    fn debug_formats_without_panic() {
        let mut buf = [0u8; 64];
        assert_ne!(debug_to_slice(ProvenState::ProvenDraw, &mut buf), "");
    }
}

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

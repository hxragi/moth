#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ZobristKey(u64);

impl ZobristKey {
    pub const EMPTY: Self = Self(0);

    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[must_use]
    pub const fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }
}

impl From<ZobristKey> for u64 {
    fn from(id: ZobristKey) -> Self {
        id.raw()
    }
}

impl From<u64> for ZobristKey {
    fn from(raw: u64) -> Self {
        Self::from_raw(raw)
    }
}

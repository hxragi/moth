#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Square(u8);

impl Square {
    pub const fn new(index: u8) -> Option<Self> {
        match index {
            0..=63 => Some(Square(index)),
            _ => None,
        }
    }

    pub const fn index(self) -> u8 {
        self.0
    }
}

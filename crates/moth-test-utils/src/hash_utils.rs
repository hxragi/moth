use core::hash::Hasher;

#[derive(Debug)]
pub struct RecordingHasher(pub u64);

impl Hasher for RecordingHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = (self.0 << 8) | u64::from(bytes.first().copied().unwrap_or(0));
    }
}

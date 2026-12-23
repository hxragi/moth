use core::{
    fmt::{Debug, Write},
    hash::Hasher,
};

pub(crate) struct RecordingHasher(pub(crate) u64);

impl Hasher for RecordingHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = (self.0 << 8) | u64::from(bytes.first().copied().unwrap_or(0));
    }
}

struct SliceWriter<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let available = self.buf.len().saturating_sub(self.pos);
        let to_copy = bytes.len().min(available);
        self.buf[self.pos..self.pos + to_copy].copy_from_slice(&bytes[..to_copy]);
        self.pos += to_copy;
        Ok(())
    }
}

pub(crate) fn debug_to_slice<T: Debug>(value: T, buf: &mut [u8]) -> &str {
    let mut writer = SliceWriter { buf, pos: 0 };
    let _ = write!(writer, "{value:?}");
    let len = writer.pos;
    core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
}

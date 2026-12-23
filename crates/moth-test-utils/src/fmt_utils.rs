use core::fmt::{Debug, Write};

#[derive(Debug)]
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

pub fn debug_to_slice<T: Debug>(value: T, buf: &mut [u8]) -> &str {
    let mut writer = SliceWriter { buf, pos: 0 };
    let _ = write!(writer, "{value:?}");
    let len = writer.pos;
    core::str::from_utf8(&writer.buf[..len]).unwrap_or("")
}

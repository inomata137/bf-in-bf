use std::io::{Read, Write};

pub struct Runtime<R: Read, W: Write, const N: usize> {
    reader: R,
    writer: W,
    mem: [u8; N],
    ptr: usize,
}

impl<R: Read, W: Write, const N: usize> Runtime<R, W, N> {
    pub const fn new(reader: R, writer: W) -> Self {
        Self {
            reader,
            writer,
            mem: [0; N],
            ptr: 0,
        }
    }

    pub(super) const fn get(&self) -> u8 {
        self.mem[self.ptr]
    }

    pub(super) const fn get_mut(&mut self) -> &mut u8 {
        &mut self.mem[self.ptr]
    }

    pub(super) const fn ptr(&self) -> usize {
        self.ptr
    }

    pub(super) const fn ptr_mut(&mut self) -> &mut usize {
        &mut self.ptr
    }

    pub(super) fn read(&mut self) {
        let dst = &mut self.mem[self.ptr..self.ptr + 1];
        self.reader.read_exact(dst).unwrap();
    }

    pub(super) fn write(&mut self) {
        self.writer.write_all(&[self.get()]).unwrap();
    }

    pub(super) const fn mem(&self) -> &[u8] {
        &self.mem
    }

    pub fn end(self) -> W {
        self.writer
    }
}

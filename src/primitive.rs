use super::{cmds, runtime::Runtime};
use std::io::{Read, Write};

#[derive(Debug, Clone)]
pub enum Cmd {
    Cell(CellCmd),
    Ptr(PtrCmd),
    Read(ReadCmd),
    Write(WriteCmd),
    While(WhileCmd),
    Inspect(Inspect),
    Seq(Vec<Cmd>),
}

impl Cmd {
    /// mutate cell value
    pub const fn cell(d: i8) -> Self {
        Self::Cell(CellCmd::new(d))
    }

    /// move pointer
    pub const fn ptr(d: isize) -> Self {
        Self::Ptr(PtrCmd::new(d))
    }

    /// read from input
    pub const fn read() -> Self {
        Self::Read(ReadCmd)
    }

    /// write to output
    pub const fn write() -> Self {
        Self::Write(WriteCmd)
    }

    /// `while` block
    pub const fn whl(cmds: Vec<Cmd>) -> Self {
        Self::While(WhileCmd::new(cmds))
    }

    /// for debug
    pub const fn inspect(f: fn(&[u8], usize)) -> Self {
        Self::Inspect(Inspect::new(f))
    }

    pub fn compile(&self, out: &mut Vec<u8>) {
        match self {
            Cmd::Cell(c) => c.compile(out),
            Cmd::Ptr(c) => c.compile(out),
            Cmd::Read(c) => c.compile(out),
            Cmd::Write(c) => c.compile(out),
            Cmd::While(c) => c.compile(out),
            Cmd::Inspect(c) => c.compile(out),
            Cmd::Seq(s) => s.iter().for_each(|c| c.compile(out)),
        }
    }

    pub fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        match self {
            Cmd::Cell(c) => c.exec(r),
            Cmd::Ptr(c) => c.exec(r),
            Cmd::Read(c) => c.exec(r),
            Cmd::Write(c) => c.exec(r),
            Cmd::While(c) => c.exec(r),
            Cmd::Inspect(c) => c.exec(r),
            Cmd::Seq(s) => s.iter().for_each(|c| c.exec(r)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CellCmd {
    d: i8,
}

impl CellCmd {
    pub const fn new(d: i8) -> Self {
        Self { d }
    }

    fn compile(&self, out: &mut Vec<u8>) {
        match self.d {
            ..0 => {
                for _ in self.d..0 {
                    match out.last() {
                        Some(&cmds::INCREMENT) => {
                            out.pop();
                            // out.push(cmds::DECREMENT)
                        }
                        _ => out.push(cmds::DECREMENT),
                    }
                }
            }
            0 => {}
            1.. => {
                for _ in 0..self.d {
                    match out.last() {
                        Some(&cmds::DECREMENT) => {
                            out.pop();
                            // out.push(cmds::INCREMENT);
                        }
                        _ => out.push(cmds::INCREMENT),
                    }
                }
            }
        }
    }

    fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        let p = r.get_mut();
        *p = p.wrapping_add(self.d as u8)
    }
}

#[derive(Debug, Clone)]
pub struct PtrCmd {
    d: isize,
}

impl PtrCmd {
    pub const fn new(d: isize) -> Self {
        Self { d }
    }

    fn compile(&self, out: &mut Vec<u8>) {
        match self.d {
            ..0 => {
                for _ in self.d..0 {
                    match out.last() {
                        Some(&cmds::RIGHT) => {
                            out.pop();
                        }
                        _ => out.push(cmds::LEFT),
                    }
                }
            }
            0 => {}
            1.. => {
                for _ in 0..self.d {
                    match out.last() {
                        Some(&cmds::LEFT) => {
                            out.pop();
                        }
                        _ => out.push(cmds::RIGHT),
                    }
                }
            }
        }
    }

    fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        let p = r.ptr_mut();
        *p = p.wrapping_add(self.d as usize);
    }
}

#[derive(Debug, Clone)]
pub struct ReadCmd;

impl ReadCmd {
    fn compile(&self, out: &mut Vec<u8>) {
        out.push(cmds::READ)
    }

    fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        r.read();
    }
}

#[derive(Debug, Clone)]
pub struct WriteCmd;

impl WriteCmd {
    fn compile(&self, out: &mut Vec<u8>) {
        out.push(cmds::WRITE);
    }

    fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        r.write();
    }
}

#[derive(Debug, Clone)]
pub struct WhileCmd {
    inner: Vec<Cmd>,
}

impl WhileCmd {
    pub const fn new(inner: Vec<Cmd>) -> Self {
        Self { inner }
    }

    fn compile(&self, out: &mut Vec<u8>) {
        out.push(cmds::WHILE);
        self.inner.iter().for_each(|c| c.compile(out));
        out.push(cmds::ENDWHILE);
    }

    fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        while r.get() != 0 {
            self.inner.iter().for_each(|c| c.exec(r));
        }
    }
}

#[derive(Debug, Clone)]
pub struct Inspect {
    f: fn(&[u8], usize),
}

impl Inspect {
    pub const fn new(f: fn(&[u8], usize)) -> Self {
        Self { f }
    }

    const fn compile(&self, _: &mut Vec<u8>) {}

    fn exec<R: Read, W: Write, const N: usize>(&self, r: &mut Runtime<R, W, N>) {
        (self.f)(r.mem(), r.ptr())
    }
}

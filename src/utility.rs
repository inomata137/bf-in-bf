use super::primitive::Cmd;

pub fn zero() -> Cmd {
    Cmd::whl(vec![Cmd::cell(-1)])
}

pub fn offset(d: isize, cmd: Cmd) -> Cmd {
    Cmd::Seq(vec![Cmd::ptr(d), cmd, Cmd::ptr(-d)])
}

/// adds `m[p]` to `m[p + dst]`, consuming `m[p]`
pub fn moveto(dst: isize) -> Cmd {
    Cmd::whl(vec![offset(dst, Cmd::cell(1)), Cmd::cell(-1)])
}

/// adds `m[p]` to `m[p + dst]`, preserving `m[p]` value.
/// `m[p + temp]` must be zeroed.
pub fn copying_add(dst: isize, temp: isize) -> Cmd {
    Cmd::Seq(vec![
        offset(temp, Cmd::inspect(|m, p| assert_eq!(m[p], 0))),
        Cmd::whl(vec![
            offset(dst, Cmd::cell(1)),
            offset(temp, Cmd::cell(1)),
            Cmd::cell(-1),
        ]),
        offset(
            temp,
            Cmd::whl(vec![offset(-temp, Cmd::cell(1)), Cmd::cell(-1)]),
        ),
    ])
}

/// runs `f` only if `m[p] == 0`, consuming `m[p]`.
/// `m[p + temp]` must be zeroed.
pub fn ifzero(temp: isize, cmd: Cmd) -> Cmd {
    Cmd::Seq(vec![
        offset(
            temp,
            Cmd::Seq(vec![Cmd::inspect(|m, p| assert_eq!(m[p], 0)), Cmd::cell(1)]),
        ),
        Cmd::whl(vec![offset(temp, Cmd::cell(-1)), zero()]),
        offset(temp, Cmd::whl(vec![Cmd::cell(-1), offset(-temp, cmd)])),
    ])
}

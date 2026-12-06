use bf_in_bf::{Cmd, cmds, utility};

fn main() {
    let interpreter = [
        read_program(),
        Cmd::ptr(-1),
        Cmd::whl(vec![Cmd::ptr(-1)]),
        Cmd::ptr(1),
        run_program(),
    ];

    let mut out = vec![];
    interpreter.iter().for_each(|c| c.compile(&mut out));
    let compiled = String::from_utf8(out).unwrap();
    println!("{compiled}")
}

/// ```text
/// initial state:
/// 00 00 00 ...
/// ^^ptr=0
///
/// final state:
/// 00 00 0? 0? ... 0? 00 00 ...
/// ^^m[0]                ^^ptr
/// ```
fn read_program() -> Cmd {
    Cmd::Seq(vec![
        Cmd::ptr(2),
        Cmd::cell(1),
        Cmd::whl(vec![
            utility::zero(),
            utility::offset(
                1,
                Cmd::Seq(vec![
                    Cmd::read(),
                    // .. 00 ?? 00 00 00 ..
                    //       ^^ptr    ^^endflag

                    // !
                    utility::offset(
                        1,
                        Cmd::Seq(vec![
                            Cmd::cell(8),
                            Cmd::whl(vec![utility::offset(-1, Cmd::cell(-4)), Cmd::cell(-1)]),
                        ]),
                    ),
                    Cmd::cell(-1),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(2, Cmd::cell(1)))),
                    // +
                    Cmd::cell(cmds::END as i8 - cmds::INCREMENT as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(1)))),
                    // ,
                    Cmd::cell(cmds::INCREMENT as i8 - cmds::READ as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(2)))),
                    // -
                    Cmd::cell(cmds::READ as i8 - cmds::DECREMENT as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(3)))),
                    // .
                    Cmd::cell(cmds::DECREMENT as i8 - cmds::WRITE as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(4)))),
                    // <
                    Cmd::cell(cmds::WRITE as i8 - cmds::LEFT as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(5)))),
                    // >
                    Cmd::cell(cmds::LEFT as i8 - cmds::RIGHT as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(6)))),
                    // [
                    utility::offset(
                        1,
                        Cmd::Seq(vec![
                            Cmd::cell(6),
                            Cmd::whl(vec![utility::offset(-1, Cmd::cell(-5)), Cmd::cell(-1)]),
                        ]),
                    ),
                    Cmd::cell(1),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(7)))),
                    // ]
                    Cmd::cell(cmds::WHILE as i8 - cmds::ENDWHILE as i8),
                    utility::copying_add(1, 2),
                    utility::offset(1, utility::ifzero(1, utility::offset(-2, Cmd::cell(8)))),
                    utility::zero(),
                    // + -> ... 01 00 00 00 00 ...
                    // ! -> ... 00 00 00 00 01 ...
                    // a -> ... 00 00 00 00 00 ...
                    //             ^^ptr    ^^endflag
                    Cmd::ptr(-1),
                    Cmd::whl(vec![Cmd::ptr(1)]),
                    // + -> ... 01 [00] 00  00  00 ...
                    // ! -> ...[00] 00  00  00  01 ...
                    // a -> ...[00] 00  00  00  00 ...
                    Cmd::cell(1),
                    utility::offset(
                        4,
                        Cmd::whl(vec![utility::offset(-4, Cmd::cell(-1)), Cmd::cell(-1)]),
                    ),
                    Cmd::ptr(1),
                    // + -> ... 01 [01] 00  00  00 ...
                    // ! -> ...[00] 00  00  00  00 ...
                    // a -> ...[01] 00  00  00  00 ...
                ]),
            ),
        ]),
    ])
}

/// memory layout:
/// ```text
///            loaded program <-|
/// 01 02 03 04 00 00 05 06 07 08 00 00 00 00 00 00 00 00 00 00 01 02 03 ...
///             ^^^^^ ^^          ^^^^^^^^ ^^^^^ ^^^^^^^^^^^^^^ |-> m
/// prog. cnt. marker  |          barrier  |     v
///      current command                   addr (big endian)
///
/// ```
/// initial state: ptr at current command
fn run_program() -> Cmd {
    Cmd::whl(vec![
        // bump program counter and clone command to barrier[1]
        Cmd::whl(vec![
            //    [  ww 00]   xx ... yy 00   zz
            // -> [ww+1 00] xx-1 ... yy 00 zz+1
            //              ^^^^ptr     ^^^^^^^barrier
            Cmd::whl(vec![Cmd::ptr(1)]),
            utility::offset(1, Cmd::cell(1)),
            Cmd::ptr(-1),
            Cmd::whl(vec![Cmd::ptr(-1)]),
            utility::offset(-1, Cmd::cell(1)),
            Cmd::ptr(1),
            Cmd::cell(-1),
        ]),
        Cmd::ptr(1),
        Cmd::whl(vec![Cmd::ptr(1)]),
        Cmd::ptr(1),
        // ptr at barrier[1]
        // 1(+)
        Cmd::Seq(vec![
            Cmd::cell(-1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    Cmd::Seq(vec![
                        Cmd::ptr(3),
                        visit_ram(),
                        Cmd::cell(1),
                        back_ram(),
                        Cmd::ptr(-7),
                    ]),
                ),
            ),
        ]),
        // 2(,)
        Cmd::Seq(vec![
            Cmd::cell(-1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    Cmd::Seq(vec![
                        Cmd::ptr(3),
                        visit_ram(),
                        Cmd::read(),
                        back_ram(),
                        Cmd::ptr(-7),
                    ]),
                ),
            ),
        ]),
        // 3(-)
        Cmd::Seq(vec![
            Cmd::cell(-1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    Cmd::Seq(vec![
                        Cmd::ptr(3),
                        visit_ram(),
                        Cmd::cell(-1),
                        back_ram(),
                        Cmd::ptr(-7),
                    ]),
                ),
            ),
        ]),
        // 4(.)
        Cmd::Seq(vec![
            Cmd::cell(-1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    Cmd::Seq(vec![
                        Cmd::ptr(3),
                        visit_ram(),
                        Cmd::write(),
                        back_ram(),
                        Cmd::ptr(-7),
                    ]),
                ),
            ),
        ]),
        // 5 (<)
        Cmd::Seq(vec![
            Cmd::cell(-1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    utility::offset(
                        4,
                        Cmd::Seq(vec![
                            // ptr at al
                            // decrement ah if al == 0, then decrement al
                            utility::copying_add(1, 2),
                            utility::offset(
                                1,
                                utility::ifzero(1, utility::offset(-2, Cmd::cell(-1))),
                            ),
                            Cmd::cell(-1),
                        ]),
                    ),
                ),
            ),
        ]),
        // 6 (>)
        Cmd::Seq(vec![
            Cmd::cell(-1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    utility::offset(
                        4,
                        Cmd::Seq(vec![
                            // ptr at al
                            // increment al, then increment ah if al == 0
                            Cmd::cell(1),
                            utility::copying_add(1, 2),
                            utility::offset(
                                1,
                                utility::ifzero(1, utility::offset(-2, Cmd::cell(1))),
                            ),
                        ]),
                    ),
                ),
            ),
        ]),
        // 8 (])
        Cmd::Seq(vec![
            Cmd::cell(-2),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    // move program counter to matching [ and override command to [
                    Cmd::Seq(vec![
                        Cmd::ptr(-1),
                        Cmd::whl(vec![Cmd::ptr(-1)]),
                        // ... 08 [00 00] ...
                        //            ^^ptr
                        Cmd::ptr(-1),
                        // move program counter to the left
                        utility::offset(-1, utility::moveto(2)),
                        // store nest depth
                        Cmd::cell(1),
                        // ... [00 01] 08 ...
                        //         ^^ptr
                        Cmd::whl(vec![
                            // move program counter to the left
                            //    ... XX [00   YY] ...
                            //                 ^^ptr
                            // -> ...[00  YY'] XX  ...
                            //            ^^^ptr

                            // move YY
                            utility::moveto(-1),
                            // ... XX  YY  00 ...
                            //             ^^ptr
                            // move XX and update YY
                            utility::offset(
                                -2,
                                Cmd::Seq(vec![
                                    // ptr at XX
                                    //  XX:  1  2  3  4  5  6  7  8
                                    // dYY:  0  0  0  0  0  0 -1 +1
                                    utility::offset(1, Cmd::cell(1)), // YY += 1
                                    utility::offset(2, Cmd::cell(8)),
                                    Cmd::cell(-8),
                                    Cmd::whl(vec![
                                        // XX != 8
                                        utility::offset(1, Cmd::cell(-2)), // YY -= 2
                                        utility::offset(2, Cmd::cell(-1)),
                                        Cmd::cell(1),
                                        Cmd::whl(vec![
                                            // XX != 7
                                            utility::offset(1, Cmd::cell(1)), // YY += 1
                                            utility::moveto(2),
                                        ]),
                                    ]),
                                ]),
                            ),
                            // ... 00  YY' XX ...
                            //             ^^ptr
                            Cmd::ptr(-1),
                            // ... 00  YY' XX ...
                            //         ^^^ptr
                        ]),
                        // ... 00  00  07 ...
                        //         ^^ptr
                        utility::offset(-1, Cmd::cell(7)),
                        Cmd::ptr(1),
                        utility::zero(),
                        // ... 07  00  00 ...
                        //             ^^ptr
                        Cmd::ptr(1),
                        Cmd::whl(vec![Cmd::ptr(1)]),
                        // ptr at barrier[0]
                        // override command at barrier[1]
                        utility::offset(1, Cmd::cell(-1)),
                    ]),
                ),
            ),
        ]),
        // 7 ([)
        Cmd::Seq(vec![
            Cmd::cell(1),
            utility::copying_add(-1, 1),
            utility::offset(
                -1,
                utility::ifzero(
                    2,
                    Cmd::Seq(vec![
                        // fetch m[p]
                        Cmd::Seq(vec![
                            Cmd::ptr(3),
                            visit_ram(),
                            utility::copying_add(-3, -4),
                            back_ram(),
                        ]),
                        // barrier[2] = not(bool(m[p]))
                        utility::offset(-5, Cmd::cell(1)),
                        Cmd::whl(vec![utility::offset(-5, Cmd::cell(-1)), utility::zero()]),
                        Cmd::ptr(-5),
                        // ... 00 00 0? ...
                        //           ^^ptr at barrier[2]
                        Cmd::whl(vec![
                            // m[p] is 0, so skip to the matching ]
                            Cmd::ptr(-3),
                            Cmd::whl(vec![Cmd::ptr(-1)]),
                            // ... 07 00 00 ...
                            //           ^^ptr
                            // store nest depth
                            Cmd::cell(1),
                            Cmd::whl(vec![
                                // move program counter to the right
                                //    ... [00  XX] YY   ...
                                //             ^^ptr
                                // -> ...  YY [00  XX'] ...

                                // move YY and update XX
                                utility::offset(
                                    1,
                                    Cmd::Seq(vec![
                                        // ptr at YY
                                        //  YY: 1  2  3  4  5  6  7  8
                                        // dXX: 0  0  0  0  0  0 +1 -1
                                        utility::offset(-1, Cmd::cell(-1)), // XX -= 1
                                        utility::offset(-2, Cmd::cell(8)),
                                        Cmd::cell(-8),
                                        Cmd::whl(vec![
                                            // YY != 8
                                            utility::offset(-1, Cmd::cell(2)),
                                            utility::offset(-2, Cmd::cell(-1)),
                                            Cmd::cell(1),
                                            Cmd::whl(vec![
                                                // YY != 7
                                                utility::offset(-1, Cmd::cell(-1)),
                                                Cmd::whl(vec![
                                                    utility::offset(-2, Cmd::cell(-1)),
                                                    Cmd::cell(1),
                                                ]),
                                            ]),
                                        ]),
                                    ]),
                                ),
                                // ... YY  XX' 00 ...
                                //         ^^^ptr
                                utility::moveto(1),
                                Cmd::ptr(1),
                                // ... YY  00  XX' ...
                                //             ^^^ptr
                            ]),
                            // ... 08  00  00 ...
                            //             ^^ptr
                            Cmd::ptr(1),
                            Cmd::whl(vec![Cmd::ptr(1)]),
                            Cmd::ptr(2),
                            // ptr at barrier[2]
                            Cmd::cell(-1),
                        ]),
                        Cmd::ptr(-2),
                    ]),
                ),
            ),
        ]),
        // clear work registers
        utility::zero(),
        Cmd::ptr(-1),
        utility::zero(),
        // move ptr to next command
        Cmd::ptr(-1),
        Cmd::whl(vec![Cmd::ptr(-1)]),
        Cmd::ptr(1),
    ])
}

/// ```text
/// initial state:
/// ...  ah  al  00  00  00  00  00  m0  m1  ...
///      ^^ptr   ^^v[0]
///
/// final state:
/// ...  ah  al  ...  [00  00  00  ah  al] mp ...
///                                        ^^ptr
/// ```
fn visit_ram() -> Cmd {
    let bump = Cmd::Seq(vec![
        // assumes ptr at v[2]

        // move m? to v[0]
        utility::offset(3, utility::moveto(-5)),
        utility::offset(
            1,
            Cmd::Seq(vec![
                // move v[4]
                utility::offset(1, utility::moveto(1)),
                // move v[3]
                utility::moveto(1),
            ]),
        ),
        // move v[2]
        utility::moveto(1),
        // move v[1]
        utility::offset(-1, utility::moveto(1)),
    ]);
    Cmd::Seq(vec![
        // clone addr
        //    ... ah  al  00  00  00  00  00  m0  m1 ...
        // -> ... ah  al [00  ah  al  ah  al] m0  m1 ...
        Cmd::Seq(vec![
            // clone ah
            Cmd::Seq(vec![
                // use v[0] as temp register
                Cmd::whl(vec![
                    utility::offset(
                        2,
                        Cmd::Seq(vec![
                            Cmd::cell(1),
                            utility::offset(
                                1,
                                Cmd::Seq(vec![Cmd::cell(1), utility::offset(2, Cmd::cell(1))]),
                            ),
                        ]),
                    ),
                    Cmd::cell(-1),
                ]),
                // move ptr to v[0]
                Cmd::ptr(2),
                utility::moveto(-2),
            ]),
            // move ptr from v[0] to al
            Cmd::ptr(-1),
            // clone al
            Cmd::Seq(vec![
                // use v[0] as temp register
                Cmd::whl(vec![
                    utility::offset(
                        1,
                        Cmd::Seq(vec![
                            Cmd::cell(1),
                            utility::offset(
                                2,
                                Cmd::Seq(vec![Cmd::cell(1), utility::offset(2, Cmd::cell(1))]),
                            ),
                        ]),
                    ),
                    Cmd::cell(-1),
                ]),
                // move ptr to v[0]
                Cmd::ptr(1),
                utility::moveto(-1),
            ]),
        ]),
        // move ptr from v[0] to v[1]
        Cmd::ptr(1),
        // ... ah  al [00  dh  dl  ah  al] m0  m1 ...
        //                 ^^ptr

        // loop for ah
        Cmd::whl(vec![
            utility::offset(
                1,
                Cmd::Seq(vec![
                    // ptr at al
                    // loop for al
                    Cmd::whl(vec![
                        // ... 00  dh>0  dl>0    ah  al  m? ...
                        //               ^^^^ptr
                        bump.clone(),
                        Cmd::ptr(1),
                        Cmd::cell(-1),
                        // ... m?    00  dh>0  dl-1  ah  al ...
                        //                     ^^^^ptr
                    ]),
                    // ... m?  00  dh>0    00  ah  al  m? ...
                    //                     ^^ptr
                    bump.clone(),
                    Cmd::ptr(1),
                    // ... m?  m?    00  dh>0  00  ah  al ...
                    //                         ^^ptr
                    Cmd::cell(-1),
                ]),
            ),
            Cmd::cell(-1),
            // ... m?  m?    00  dh-1  FF  ah  al ...
            //                   ^^^^ptr
        ]),
        // ... m?  m?  00  00  dl  ah  al ...
        //                 ^^ptr
        Cmd::ptr(1),
        // ... m?  m?  00  00  dl  ah  al ...
        //                     ^^ptr
        Cmd::whl(vec![bump.clone(), Cmd::ptr(1), Cmd::cell(-1)]),
        // ... m?  m?  00  00  00  ah  al ...
        //                     ^^ptr
        Cmd::ptr(3),
    ])
}

/// ```text
/// initial state:
/// ...  ah  al  ...  [00  00  ??  ah  al] mp ...
///                                        ^^ptr
/// final state:
/// ...  ah  al  00  00  ??  00  00  m0  m1  ...
///              ^^v[0]  ^^ptr
/// ```
fn back_ram() -> Cmd {
    let bump_back = Cmd::Seq(vec![
        // assume ptr at v[4]
        utility::offset(
            -1,
            Cmd::Seq(vec![
                utility::offset(-1, utility::moveto(-1)), // move v[2]
                utility::moveto(-1),                      // move v[3]
            ]),
        ),
        utility::moveto(-1),                     // move v[4]
        utility::offset(-5, utility::moveto(5)), // move m?
    ]);
    Cmd::Seq(vec![
        Cmd::ptr(-2),
        // loop for ah
        Cmd::whl(vec![
            utility::offset(
                1,
                Cmd::Seq(vec![
                    // loop for al
                    Cmd::whl(vec![
                        // ... m?  00  00  ??  ah>0  al ...
                        //         ^^v[0]            ^^ptr
                        bump_back.clone(),
                        Cmd::ptr(-1),
                        Cmd::cell(-1),
                        // ... 00  00  ??  ah>0  al-1  m? ...
                        //     ^^v[0]            ^^^^ptr
                    ]),
                    // ... 00  00  ??  ah>0  00  m? ...
                    //     ^^v[0]            ^^ptr
                    bump_back.clone(),
                    Cmd::ptr(-1),
                    Cmd::cell(-1),
                    // ... 00  00  ??  ah>0  FF  m? ...
                    //     ^^v[0]            ^^ptr
                ]),
            ),
            Cmd::cell(-1),
            // ... 00  00  ??  ah-1  FF  m? ...
            //     ^^v[0]      ^^^^ptr
        ]),
        // ... 00  00  ??  00  al  m? ...
        //     ^^v[0]      ^^ptr
        utility::offset(
            1,
            Cmd::whl(vec![
                // ... 00  00  ??  00  al  m? ...
                //     ^^v[0]          ^^ptr
                bump_back.clone(),
                Cmd::ptr(-1),
                Cmd::cell(-1),
            ]),
            // ... 00  00  ??  00  00  m? ...
            //     ^^v[0]          ^^ptr
        ),
        // ... 00  00  ??  00  00  m? ...
        //     ^^v[0]      ^^ptr
        Cmd::ptr(-1),
        // ... 00  00  ??  00  00  m? ...
        //     ^^v[0]  ^^ptr
    ])
}

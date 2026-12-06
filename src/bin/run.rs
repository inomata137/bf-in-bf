use bf_in_bf::cmds;
use std::fs::File;
use std::io::Read;

fn main() {
    let code: String = std::env::args()
        .skip(1)
        .map(|arg| {
            let mut buf = String::new();
            File::open(arg).unwrap().read_to_string(&mut buf).unwrap();
            buf
        })
        .collect();
    let output = run(&code);

    println!("{}", String::from_utf8(output).unwrap());
}

fn run(code: &str) -> Vec<u8> {
    let (program, input) = code.split_once('!').unwrap();
    let program = program.as_bytes();
    let input = input.as_bytes();
    let mut read_count = 0;
    let mut output = vec![];
    let mut pc = 0;
    let mut mem = vec![0u8; 30000];
    let mut ptr = 0;

    while let Some(&command) = program.get(pc) {
        match command {
            cmds::INCREMENT => mem[ptr] = mem[ptr].wrapping_add(1),
            cmds::DECREMENT => mem[ptr] = mem[ptr].wrapping_sub(1),
            cmds::RIGHT => ptr += 1,
            cmds::LEFT => ptr -= 1,
            cmds::READ => {
                mem[ptr] = input[read_count];
                read_count += 1
            }
            cmds::WRITE => output.push(mem[ptr]),
            cmds::WHILE if mem[ptr] == 0 => {
                let mut nest = 0;
                loop {
                    pc += 1;
                    match (program[pc], nest) {
                        (cmds::ENDWHILE, 0) => break,
                        (cmds::ENDWHILE, _) => nest -= 1,
                        (cmds::WHILE, _) => nest += 1,
                        _ => {}
                    }
                }
            }
            cmds::ENDWHILE if mem[ptr] != 0 => {
                let mut nest = 0;
                loop {
                    pc -= 1;
                    match (program[pc], nest) {
                        (cmds::WHILE, 0) => break,
                        (cmds::WHILE, _) => nest -= 1,
                        (cmds::ENDWHILE, _) => nest += 1,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        pc += 1;
    }
    output
}

use std::fs::{File, read};
use std::io::{BufWriter, Write};

const HALT: u16 = 0;
const SET: u16 = 1;
const PUSH: u16 = 2;
const POP: u16 = 3;
const EQ: u16 = 4;
const GT: u16 = 5;
const JMP: u16 = 6;
const JT: u16 = 7;
const JF: u16 = 8;
const ADD: u16 = 9;
const MULT: u16 = 10;
const MOD: u16 = 11;
const AND: u16 = 12;
const OR: u16 = 13;
const NOT: u16 = 14;
const RMEM: u16 = 15;
const WMEM: u16 = 16;
const CALL: u16 = 17;
const RET: u16 = 18;
const OUT: u16 = 19;
const IN: u16 = 20;
const NOOP: u16 = 21;

fn is_register(value: u16) -> bool {
    value >= 32768 && value <= 32775
}

fn get_operand(value: u16) -> String {
    match value {
        32768..=32775 => {
            let register = (value % 32767) as usize;

            format!("r{}", register)
        }
        _ => value.to_string(),
    }
}

fn main() {
    let bytes = read("challenge.bin").unwrap();
    let words: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();

    let mut ip = 0;

    let asm = File::create("challenge.asm").unwrap();
    let mut buf_writer = BufWriter::new(asm);

    let mut line: String;
    loop {
        if words.len() == ip {
            break;
        }
        line = format!("{:#x}", ip);

        let opcode = words[ip];
        // println!("line - {}, opcode - {:?}", ip, opcode);

        match opcode {
            HALT => {
                line = format!("{}: halt", line);
                ip += 1;
            }
            SET => {
                let register = get_operand(words[ip + 1]);
                let value = get_operand(words[ip + 2]);

                line = format!("{}: set {} {}", line, register, value);
                ip += 3;
            }
            PUSH => {
                let address = ip + 1;
                let value = get_operand(words[address]);

                line = format!("{}: push {}", line, value);
                ip += 2;
            }
            POP => {
                let register = get_operand(words[ip + 1]);
                line = format!("{}: pop {}", line, register);
                ip += 2
            }
            EQ => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: eq {} {} {}", line, register, a, b);

                ip += 4;
            }
            GT => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: gt {} {} {}", line, register, a, b);

                ip += 4;
            }
            JMP => {
                line = format!("{}: jmp {:#x}", line, words[ip + 1]);

                ip += 2;
            }
            JT => {
                let condition = get_operand(words[ip + 1]);
                let jump_to_address = words[ip + 2];

                if is_register(jump_to_address) {
                    line = format!(
                        "{}: jt {} {}",
                        line,
                        condition,
                        get_operand(jump_to_address)
                    );
                } else {
                    line = format!("{}: jt {} {:#x}", line, condition, jump_to_address);
                }

                ip += 3;
            }
            JF => {
                let condition = get_operand(words[ip + 1]);
                let jump_to_address = words[ip + 2];

                if is_register(jump_to_address) {
                    line = format!(
                        "{}: jf {} {}",
                        line,
                        condition,
                        get_operand(jump_to_address)
                    );
                } else {
                    line = format!("{}: jf {} {:#x}", line, condition, jump_to_address);
                }

                ip += 3;
            }
            ADD => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: add {} {} {}", line, register, a, b);
                ip += 4;
            }
            MULT => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: mult {} {} {}", line, register, a, b);
                ip += 4;
            }
            MOD => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: mod {} {} {}", line, register, a, b);
                ip += 4;
            }
            AND => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: and {} {} {}", line, register, a, b);

                ip += 4;
            }
            OR => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);
                let b = get_operand(words[ip + 3]);

                line = format!("{}: or {} {} {}", line, register, a, b);

                ip += 4;
            }
            NOT => {
                let register = get_operand(words[ip + 1]);
                let a = get_operand(words[ip + 2]);

                line = format!("{}: not {} {}", line, register, a);

                ip += 3;
            }
            RMEM => {
                let register = get_operand(words[ip + 1]);
                let address = get_operand(words[ip + 2]);

                line = format!("{}: rmem {} {}", line, register, address);
                ip += 3;
            }
            WMEM => {
                let address = words[ip + 1];
                let value = get_operand(words[ip + 2]);

                line = format!("{}: wmem {:#x} {}", line, address, value);
                ip += 3;
            }
            CALL => {
                let jump_to = words[ip + 1];
                if is_register(jump_to) {
                    line = format!("{}: call {}", line, get_operand(words[ip + 1]));
                } else {
                    line = format!("{}: call {:#x}", line, jump_to);
                }
                ip += 2;
            }
            RET => {
                line = format!("{}: ret", line);
                ip += 1;
            }
            OUT => {
                if is_register(words[ip + 1]) {
                    line = format!("{}: out {}", line, get_operand(words[ip + 1]));
                } else {
                    let value = String::from_utf16(&[words[ip + 1].clone()]).unwrap();
                    line = format!("{}: out {:?}", line, value);
                }

                ip += 2;
            }
            IN => {
                let register = get_operand(words[ip + 1]);

                line = format!("{}: in {}", line, register);

                ip += 2;
            }
            NOOP => {
                line = format!("{}: noop", line);
                ip += 1;
            }
            _ => {
                let value = get_operand(words[ip]);
                line = format!("{}: {}", line, value);
                ip += 1;
            }
        }

        writeln!(buf_writer, "{}", line).unwrap();
    }
    // todo!("Disassemble");
}

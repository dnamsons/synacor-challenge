use std::io::stdin;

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

pub struct VirtualMachine {
    pub ip: usize,
    pub buffer: String,
    pub memory: Vec<u16>,
    pub registers: [u16; 8],
    pub stack: Vec<u16>,
}

impl VirtualMachine {
    pub fn run(&mut self) {
        loop {
            let opcode = self.memory[self.ip];

            // println!("{:?}, ip - {:?}", word, self.ip);
            match opcode {
                HALT => break,
                SET => {
                    let register = self.memory[self.ip + 1] as usize;
                    let value_address = self.ip + 2;
                    let value = self.get_operand(self.memory[value_address]);

                    self.set_register(register, value);
                    self.ip = self.ip + 3;
                    continue;
                }
                PUSH => {
                    let address = self.ip + 1;
                    let value = self.get_operand(self.memory[address]);

                    self.push_to_stack(value);
                    self.ip = self.ip + 2;
                    continue;
                }
                POP => {
                    let register = self.memory[self.ip + 1] as usize;
                    let value = self.pop_stack();
                    self.set_register(register, value);
                }
                EQ => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    if a == b {
                        self.set_register(register, 1);
                    } else {
                        self.set_register(register, 0);
                    }

                    self.ip += 4;
                    continue;
                }
                GT => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    if a > b {
                        self.set_register(register, 1);
                    } else {
                        self.set_register(register, 0);
                    }

                    self.ip += 4;
                    continue;
                }
                JMP => {
                    let address = self.ip + 1;
                    self.ip = self.get_operand(self.memory[address]) as usize;

                    continue;
                }
                JT => {
                    let condition = self.get_operand(self.memory[self.ip + 1]);

                    if condition != 0 {
                        let address = self.ip + 2;
                        self.ip = self.get_operand(self.memory[address]) as usize;
                        continue;
                    }

                    self.ip = self.ip + 3;
                    continue;
                }
                JF => {
                    let condition = self.get_operand(self.memory[self.ip + 1]);

                    if condition == 0 {
                        let address = self.ip + 2;
                        self.ip = self.get_operand(self.memory[address]) as usize;
                        continue;
                    }

                    self.ip = self.ip + 3;
                    continue;
                }
                ADD => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    let sum = (a + b) % 32768;
                    self.set_register(register, sum);
                    self.ip += 4;
                    continue;
                }
                MULT => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]) as usize;
                    let b = self.get_operand(self.memory[self.ip + 3]) as usize;

                    let product = ((a * b) % 32768) as u16;
                    self.set_register(register, product);
                    self.ip += 4;
                    continue;
                }
                MOD => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    let modulo = a % b;
                    self.set_register(register, modulo);
                    self.ip += 4;
                    continue;
                }
                AND => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    self.set_register(register, a & b);

                    self.ip += 4;
                    continue;
                }
                OR => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    self.set_register(register, a | b);

                    self.ip += 4;
                    continue;
                }
                NOT => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);

                    self.set_register(register, a ^ 0x7FFF);

                    self.ip += 3;
                    continue;
                }
                RMEM => {
                    let register = self.memory[self.ip + 1] as usize;
                    let address = self.get_operand(self.memory[self.ip + 2]);

                    let value = self.memory[address as usize];
                    self.set_register(register, value);
                    self.ip += 3;
                    continue;
                }
                WMEM => {
                    let address = self.get_operand(self.memory[self.ip + 1]);
                    let value = self.get_operand(self.memory[self.ip + 2]);

                    self.memory[address as usize] = value;
                    self.ip += 3;
                    continue;
                }
                CALL => {
                    self.push_to_stack((self.ip + 2) as u16);

                    self.ip = self.get_operand(self.memory[self.ip + 1]) as usize;

                    continue;
                }
                RET => {
                    let address = self.pop_stack();

                    self.ip = address as usize;
                    continue;
                }
                OUT => {
                    let value = self.get_operand(self.memory[self.ip + 1]);
                    print!("{}", String::from_utf16(&[value.clone()]).unwrap());
                    self.ip += 2;
                    continue;
                }
                IN => {
                    if self.buffer.len() == 0 {
                        let stdin = stdin();
                        stdin.read_line(&mut self.buffer).unwrap();
                    }

                    if self.buffer.contains("dump") {
                        let bytes: Vec<u8> = self
                            .memory
                            .iter()
                            .flat_map(|word| word.to_le_bytes())
                            .collect();
                        std::fs::write("output.bin", bytes).unwrap();
                        println!("Dumped! Current ip - {:?}", self.ip);
                        break;
                    } else if self.buffer.contains("patch") {
                        self.memory[0x1561] = 21;

                        self.memory[0x157e] = 1;
                        self.memory[0x157f] = 32775;
                        self.memory[0x1580] = 25734;

                        self.memory[0x1581] = 1;
                        self.memory[0x1582] = 32768;
                        self.memory[0x1583] = 6;

                        self.memory[0x1584] = 21;
                        self.memory[0x1585] = 21;
                        self.memory[0x1586] = 21;

                        self.memory[0x1587] = 21;
                        self.memory[0x1588] = 21;
                        println!("Patched!");
                        self.buffer.clear();
                        continue;
                    } else {
                        let register = self.memory[self.ip + 1] as usize;
                        let value = self.buffer.chars().next().unwrap() as u16;

                        self.set_register(register, value);
                        self.buffer = self.buffer.chars().skip(1).collect();

                        self.ip += 2;
                        continue;
                    }
                }
                // noop
                21 => (),
                // noop etc.
                _ => (),
            }
            self.ip += 1
        }
    }

    fn push_to_stack(&mut self, value: u16) {
        self.stack.push(value);
    }

    fn pop_stack(&mut self) -> u16 {
        self.stack.pop().unwrap()
    }

    fn set_register(&mut self, register: usize, value: u16) {
        // println!("Setting register {:?} to {:?}", register % 32768, value);

        self.registers[register % 32768] = value;
    }

    fn get_operand(&self, value: u16) -> u16 {
        // println!("Getting operand {:?}", value);
        match value {
            32768..=32775 => {
                let register = (value % 32768) as usize;
                let value = self.registers[register];
                // println!("Get value from register {:?} ({:?})", register, value);
                value
            }
            _ => value,
        }
    }
}

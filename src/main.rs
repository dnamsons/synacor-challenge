use std::{fs::read, io::stdin};

#[derive(Default)]
struct VirtualMachine {
    ip: usize,
    buffer: String,
    memory: Vec<u16>,
    registers: [u16; 8],
    stack: Vec<u16>,
}

impl VirtualMachine {
    fn run(&mut self) {
        loop {
            let opcode = self.memory[self.ip];

            // println!("{:?}, ip - {:?}", word, self.ip);
            match opcode {
                // halt
                0 => break,
                1 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let value_address = self.ip + 2;
                    let value = self.get_operand(self.memory[value_address]);

                    self.set_register(register, value);
                    self.ip = self.ip + 3;
                    continue;
                }
                // push
                2 => {
                    let address = self.ip + 1;
                    let value = self.get_operand(self.memory[address]);

                    self.push_to_stack(value);
                    self.ip = self.ip + 2;
                    continue;
                }
                // pop
                3 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let value = self.pop_stack();
                    self.set_register(register, value);
                }
                // eq
                4 => {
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
                // gt
                5 => {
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
                // jmp
                6 => {
                    let address = self.ip + 1;
                    self.ip = self.get_operand(self.memory[address]) as usize;

                    // println!(
                    //     "jmp to {}, contents: {:?}",
                    //     address, self.memory[self.ip]
                    // );
                    continue;
                }
                // jt
                7 => {
                    let condition = self.get_operand(self.memory[self.ip + 1]);

                    // println!("Attempting jt with condition {}", condition);
                    if condition != 0 {
                        let address = self.ip + 2;
                        self.ip = self.get_operand(self.memory[address]) as usize;
                        // println!(
                        //     "jt to {}, contents: {:?}, condition: {:?}",
                        //     address, self.memory[self.ip], condition
                        // );
                        continue;
                    }

                    self.ip = self.ip + 3;
                    continue;
                }
                // jf
                8 => {
                    let condition = self.get_operand(self.memory[self.ip + 1]);

                    // println!("Attempting jf with condition {}", condition);
                    if condition == 0 {
                        let address = self.ip + 2;
                        self.ip = self.get_operand(self.memory[address]) as usize;
                        // println!(
                        //     "jf to {}, contents: {:?}, condition: {:?}",
                        //     address, self.memory[self.ip], condition
                        // );
                        continue;
                    }

                    self.ip = self.ip + 3;
                    continue;
                }
                // add
                9 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    let sum = (a + b) % 32768;
                    self.set_register(register, sum);
                    self.ip += 4;
                    continue;
                }
                // mult
                10 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]) as usize;
                    let b = self.get_operand(self.memory[self.ip + 3]) as usize;

                    let product = ((a * b) % 32768) as u16;
                    self.set_register(register, product);
                    self.ip += 4;
                    continue;
                }
                // mod
                11 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    let modulo = a % b;
                    self.set_register(register, modulo);
                    self.ip += 4;
                    continue;
                }
                // and
                12 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    self.set_register(register, a & b);

                    self.ip += 4;
                    continue;
                }
                // or
                13 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);
                    let b = self.get_operand(self.memory[self.ip + 3]);

                    self.set_register(register, a | b);

                    self.ip += 4;
                    continue;
                }
                // not
                14 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let a = self.get_operand(self.memory[self.ip + 2]);

                    self.set_register(register, a ^ 0x7FFF);

                    self.ip += 3;
                    continue;
                }
                // rmem
                15 => {
                    let register = self.memory[self.ip + 1] as usize;
                    let address = self.get_operand(self.memory[self.ip + 2]);

                    let value = self.memory[address as usize];
                    self.set_register(register, value);
                    // println!("rmem: Read memory {:?}, write into {:?}", value, register);
                    self.ip += 3;
                    continue;
                }
                // wmem
                16 => {
                    let address = self.get_operand(self.memory[self.ip + 1]);
                    let value = self.get_operand(self.memory[self.ip + 2]);

                    self.memory[address as usize] = value;
                    // println!("wmem: Read memory {:?}, write into {:?}", value, address);
                    self.ip += 3;
                    continue;
                }
                // call
                17 => {
                    self.push_to_stack((self.ip + 2) as u16);

                    self.ip = self.get_operand(self.memory[self.ip + 1]) as usize;
                    // println!(
                    //     "Call to address {:?}, next instruction address {:?}",
                    //     self.ip,
                    //     self.ip + 2
                    // );

                    continue;
                }
                18 => {
                    let address = self.pop_stack();

                    self.ip = address as usize;
                    continue;
                }
                // out
                19 => {
                    let value = self.get_operand(self.memory[self.ip + 1]);
                    print!("{}", String::from_utf16(&[value.clone()]).unwrap());
                    self.ip += 2;
                    continue;
                }
                // in
                20 => {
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

fn main() {
    let bytes = read("challenge.bin").unwrap();
    let words: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();

    let mut virtual_machine = VirtualMachine {
        ip: 0,
        buffer: String::new(),
        memory: vec![0; 32768],
        registers: [0; 8],
        stack: Vec::new(),
    };
    virtual_machine.memory[..words.len()].copy_from_slice(&words);

    virtual_machine.run();
}

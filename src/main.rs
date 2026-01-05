use std::fs::read;
use vm::VirtualMachine;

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

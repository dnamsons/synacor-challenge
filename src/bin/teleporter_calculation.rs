use std::collections::HashMap;

struct Solver {
    cache: HashMap<(u16, u16), u16>,
    stack: Vec<u16>,
    reg1: u16,
    reg2: u16,
    reg8: u16,
}

impl Solver {
    /// Essentially a raw translation of the assembly
    /// Except for memoization to improve the speed.
    /// More speed could be gained by optimization
    /// Or by parallel execution
    ///
    /// ```asm
    /// 0x17a1: jt r1 0x17a9
    /// 0x17a4: add r1 r2 1
    /// 0x17a8: ret
    /// 0x17a9: jt r2 0x17b6
    /// 0x17ac: add r1 r1 32767
    /// 0x17b0: set r2 r8
    /// 0x17b3: call 0x17a1
    /// 0x17b5: ret
    /// 0x17b6: push r1
    /// 0x17b8: add r2 r2 32767
    /// 0x17bc: call 0x17a1
    /// 0x17be: set r2 r1
    /// 0x17c1: pop r1
    /// 0x17c3: add r1 r1 32767
    /// 0x17c7: call 0x17a1
    /// 0x17c9: ret
    /// ```
    fn solve(&mut self) {
        if let Some(v) = self.cache.get(&(self.reg1, self.reg2)) {
            self.reg1 = *v;
            return;
        }

        let initial_reg1 = self.reg1;
        let initial_reg2 = self.reg2;

        if self.reg1 == 0 {
            self.reg1 = self.reg2.wrapping_add(1);
        } else if self.reg2 == 0 {
            self.reg1 = self.reg1 - 1;
            self.reg2 = self.reg8;
            self.solve();
        } else {
            self.stack.push(self.reg1);
            self.reg2 -= 1;
            self.solve();
            self.reg2 = self.reg1;
            self.reg1 = self.stack.pop().unwrap();
            self.reg1 -= 1;
            self.solve();
        }

        self.cache.insert((initial_reg1, initial_reg2), self.reg1);
    }
}

fn main() {
    let mut i = 1;

    loop {
        println!("i - {}", i);
        if i == 32768 {
            break;
        }

        let mut solver = Solver {
            cache: HashMap::new(),
            stack: vec![],
            reg1: 4,
            reg2: 1,
            reg8: i,
        };

        solver.solve();
        println!("{}", solver.reg1);
        if solver.reg1 == 6 {
            println!("solved {}", i);
            break;
        }

        i += 1;
        solver.cache = HashMap::new();
    }
}

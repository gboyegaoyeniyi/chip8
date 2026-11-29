use rand::{Rng, RngExt};
use std::{fs, io, path::Path};

pub struct Chip8 {
    memory: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: [u16; 16],
    sp: u8,
    delay_timer: u8,
    sound_timer: u8,
    pub display: [bool; 64 * 32],
    pub keypad: [bool; 16],
}

const START_ADDR: usize = 0x200;
const FONT_START_ADDR: usize = 0x50;
const FONT_SIZE: usize = 80;

const FONTS: [u8; FONT_SIZE] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
]; // copied fonts at some random site...

impl Chip8 {
    pub fn new() -> Self {
        let mut chip8 = Chip8 {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: START_ADDR as u16,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            display: [false; 64 * 32],
            keypad: [false; 16],
        };

        chip8.memory[FONT_START_ADDR..FONT_START_ADDR + FONT_SIZE].copy_from_slice(&FONTS);
        chip8
    }

    pub fn load_rom(&mut self, rom_path: impl AsRef<Path>) -> io::Result<()> {
        let rom_data = fs::read(rom_path)?;
        let end = START_ADDR + rom_data.len();
        self.memory[START_ADDR..end].copy_from_slice(&rom_data);
        self.pc = START_ADDR as u16;
        Ok(())
    }

    pub fn cycle(&mut self) {
        let pc = self.pc as usize;
        let opcode: u16 = ((self.memory[pc] as u16) << 8) | ((self.memory[pc + 1]) as u16);

        self.pc += 2;

        let nibbles = (
            (opcode & 0xF000) >> 12,
            (opcode & 0x0F00) >> 8,
            (opcode & 0x00F0) >> 4,
            (opcode & 0x000F),
        );

        let nnn = opcode & 0x0FFF;
        let nn = (opcode & 0x00FF) as u8;
        let x = nibbles.1 as usize;
        let y = nibbles.2 as usize;
        let n = nibbles.3 as usize;

        // Instruction execution

        match nibbles {
            // 00E0: Clear screen
            (0x0, 0x0, 0xE, 0x0) => {
                self.display.fill(false);
            }

            // OOEE: Return from subroutine
            (0x0, 0x0, 0xE, 0xE) => {
                self.sp -= 1;
                self.pc = self.stack[self.sp as usize];
            }

            // 1NNN: Jump
            (0x1, _, _, _) => {
                self.pc = nnn;
            }

            // 2NNN: Cal subroutine at NNN
            (0x2, _, _, _) => {
                self.stack[self.sp as usize] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }

            // 3XNN:
            (0x3, _, _, _) => {
                if self.v[x] == nn {
                    self.pc += 2;
                }
            }

            // 4XNN:
            (0x4, _, _, _) => {
                if self.v[x] != nn {
                    self.pc += 2;
                }
            }

            // 5XY0:
            (0x5, _, _, 0x0) => {
                if self.v[x] == self.v[y] {
                    self.pc += 2;
                }
            }

            // 6XNN: Set
            (0x6, _, _, _) => {
                self.v[x] = nn;
            }

            // 7XNN: Add
            (0x7, _, _, _) => {
                self.v[x] = self.v[x].wrapping_add(nn);
            }

            // 8XY0:
            (0x8, _, _, 0x0) => {
                self.v[x] = self.v[y];
            }

            // 8XY1:
            (0x8, _, _, 0x1) => {
                self.v[x] |= self.v[y];
            }

            // 8XY2:
            (0x8, _, _, 0x2) => {
                self.v[x] &= self.v[y];
            }

            // 8XY3:
            (0x8, _, _, 0x3) => {
                self.v[x] ^= self.v[y];
            }

            // 8XY4:
            (0x8, _, _, 0x4) => {
                let (sum, carry) = self.v[x].overflowing_add(self.v[y]);
                self.v[0xF] = carry as u8;
                self.v[x] = sum;
            }

            // 8XY5:
            (0x8, _, _, 0x5) => {
                let (diff, borrow) = self.v[x].overflowing_sub(self.v[y]);
                self.v[0xF] = u8::from(!borrow);
                self.v[x] = diff;
            }

            // 8XY6:
            (0x8, _, _, 0x6) => {
                let lsb = self.v[x] & 0x1;
                // if lsb == 1 {
                //     self.v[x] = 1;
                // } else {
                //     self.v[x] = 0;
                // }
                self.v[0xF] = lsb;
                self.v[x] >>= 1;
            }

            // 8XY7:
            (0x8, _, _, 0x7) => {
                let (diff, borrow) = self.v[y].overflowing_sub(self.v[x]);
                self.v[0xF] = u8::from(!borrow);
                self.v[x] = diff;
            }

            // 8XYE:
            (0x8, _, _, 0xE) => {
                let msb = self.v[x] >> 7;
                self.v[0xF] = msb;
                self.v[x] <<= 1;
            }

            // 9XY0:
            (0x9, _, _, 0x0) => {
                if self.v[x] != self.v[y] {
                    self.pc += 2;
                }
            }

            // ANNN: Set index
            (0xA, _, _, _) => {
                self.i = nnn;
            }

            // BNNN:
            (0xB, _, _, _) => {
                self.pc = nnn.wrapping_add(self.v[0x0] as u16);
            }

            // CXNN:
            (0xC, _, _, _) => {
                self.v[x] = rand::rng().random::<u8>() & nn;
            }

            // DXYN: Display
            (0xD, _, _, _) => {
                let x_start = (self.v[x] as usize) % 64;
                let y_start = (self.v[y] as usize) % 32;
                self.v[0xF] = 0;

                for row in 0..n {
                    if y_start + row >= 32 {
                        break;
                    }

                    let sprite_byte = self.memory[(self.i as usize) + row];

                    for col in 0..8 {
                        if x_start + col >= 64 {
                            break;
                        }

                        if sprite_byte & (0x80 >> col) != 0 {
                            let idx = (y_start + row) * 64 + (x_start + col);

                            if self.display[idx] {
                                self.v[0xF] = 1;
                            }

                            self.display[idx] ^= true;
                        }
                    }
                }
            }

            // EX9E:
            (0xE, _, 0x9, 0xE) => {
                let key = (self.v[x] & 0x0F) as usize;
                if self.keypad[key] {
                    self.pc += 2;
                }
            }

            // EXA1:
            (0xE, _, 0xA, 0x1) => {
                let key = (self.v[x] & 0x0F) as usize;
                if !self.keypad[key] {
                    self.pc += 2;
                }
            }

            // FX07: Set Vx to the delay timer value
            (0xF, _, 0x0, 0x7) => {
                self.v[x] = self.delay_timer;
            }

            // FX0A: Store value of pressed key in Vx
            (0xF, _, 0x0, 0xA) => {
                if let Some(key) = self.keypad.iter().position(|&pressed| pressed) {
                    self.v[x] = key as u8;
                } else {
                    self.pc -= 2;
                }
            }

            // FX15: Set the delay_timer to the value of Vx
            (0xF, _, 0x1, 0x5) => {
                self.delay_timer = self.v[x];
            }

            // FX18: Set the sound_timer to the value of Vx
            (0xF, _, 0x1, 0x8) => {
                self.sound_timer = self.v[x];
            }

            // FX1E:
            (0xF, _, 0x1, 0xE) => {
                self.i = self.i.wrapping_add(self.v[x] as u16);
            }

            // FX29: Set I to the start address of digit at Vx in of the built in font sets
            (0xF, _, 0x2, 0x9) => {
                let digit = (self.v[x] & 0x0F) as u16;
                self.i = (FONT_START_ADDR as u16) + (digit * 5); // mutipying by 5 giving each font sprite is 5  byte long
            }

            // FX33: Stores BCD from Vx to memory location at I, I+1, I+2
            (0xF, _, 0x3, 0x3) => {
                let value = self.v[x];
                let i = self.i as usize;

                self.memory[i] = value / 100;
                self.memory[i + 1] = (value / 10) % 10;
                self.memory[i + 2] = value % 10
            }

            // FX55: Stores register from 0 through x to i through x
            (0xF, _, 0x5, 0x5) => {
                let i = self.i as usize;
                
                self.memory[i..=i+x].copy_from_slice(&self.v[0..=x]);
            }

            // FX65: Fills register 0 through x with memory i through x 
            (0xF, _, 0x6, 0x5) => {
                let i = self.i as usize;
                
                self.v[0..=x].copy_from_slice(&self.memory[i..=i+x]);
            }
             
            _ => todo!("Unimplemented opcode: {}", opcode),
        }
    }

    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }

        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }

    pub fn is_beeping(&self) -> bool {
        self.sound_timer > 0
    }
}

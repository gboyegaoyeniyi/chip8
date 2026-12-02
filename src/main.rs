use std::io;

use minifb::{Key, Window, WindowOptions};

mod chip8;

fn main() -> io::Result<()> {
    let mut chip8 = chip8::Chip8::new();
    let rom = "../chip8/ibm_logo.ch8";
    chip8.load_rom(rom).expect("Failed to read rom file");

    // Minifb Window for Chip8
    const CHIP8_WIDTH: usize = 64;
    const CHIP8_HEIGHT: usize = 32;
    const WINDOW_SCALE: usize = 10;

    
    const WINDOW_WIDTH: usize = CHIP8_WIDTH * WINDOW_SCALE;
    const WINDOW_HEIGHT: usize = CHIP8_HEIGHT * WINDOW_SCALE;

    let mut buffer: Vec<u32> = vec![0; CHIP8_WIDTH * CHIP8_HEIGHT];

    let mut window = Window::new(
        "Chip8 Test - ESC to escape",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| panic!("{}", e));

    for _ in 0..25 {
        chip8.cycle();
    }
    
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for (i, &pixel) in chip8.display.iter().enumerate() {
            buffer[i] = if pixel {0x00FF_FFFF} else {0x0000_0000}
        }
        window.update_with_buffer(&buffer, CHIP8_WIDTH, CHIP8_HEIGHT).unwrap();
    }


    // for y in 0..32 {
    //     for x in 0..64 {
    //         let pixel = chip8.display[y * 64 + x];
    //         print!("{}", if pixel { "##" } else { "  " });
    //     }
    //     println!();
    // }

    Ok(())
}

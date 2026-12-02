use std::{env, io};
use minifb::{Key, Window, WindowOptions};

mod chip8;

// Window config for Chip8
const CHIP8_WIDTH: usize = 64;
const CHIP8_HEIGHT: usize = 32;
const WINDOW_SCALE: usize = 10;
const WINDOW_WIDTH: usize = CHIP8_WIDTH * WINDOW_SCALE;
const WINDOW_HEIGHT: usize = CHIP8_HEIGHT * WINDOW_SCALE;

// Input key mappings
const KEYMAP: [Key; 16] = [
    Key::X,    // 0
    Key::Key1, // 1
    Key::Key2, // 2
    Key::Key3, // 3
    Key::Q,    // 4
    Key::W,    // 5
    Key::E,    // 6
    Key::A,    // 7
    Key::S,    // 8
    Key::D,    // 9
    Key::Z,    // A
    Key::C,    // B
    Key::Key4, // C
    Key::R,    // D
    Key::F,    // E
    Key::V,    // F
];


fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <rom_path>", args[0]);
        std::process::exit(1);
    }

    let rom_path = &args[1];
    let mut chip8 = chip8::Chip8::new();
    chip8.load_rom(rom_path).expect("Failed to read rom file");

   

    let mut buffer: Vec<u32> = vec![0; CHIP8_WIDTH * CHIP8_HEIGHT];
    let mut window = Window::new(
        "Chip8 WINDOW - ESC to escape",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| panic!("{}", e));

    window.set_target_fps(60);

    let cycle_per_frame = 10;
    
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Hanlding key presses, and update keypad
        for (i, &key) in KEYMAP.iter().enumerate() {
            chip8.keypad[i] = window.is_key_down(key);
        }

        for _ in 0..cycle_per_frame {
            chip8.cycle();
        }

        chip8.tick_timers();
        
        for (i, &pixel) in chip8.display.iter().enumerate() {
            buffer[i] = if pixel {0x00FF_FFFF} else {0x0000_0000}
        }
        window.update_with_buffer(&buffer, CHIP8_WIDTH, CHIP8_HEIGHT).unwrap();
    }

    Ok(())
}

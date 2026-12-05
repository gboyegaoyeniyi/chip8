# CHIP-8 Emulator

The chip-8 emulator (interpreter or virtual machine) is orignally said to be designed for the COSMAC-VIP computer or something.

Its not technically an emulator, becuase an equivalent hardware cpu never actually existed, it was designed natively as an emulator itself. This is to make it easy for this ancient programmer to create games and have there games run on any computer in the workd that has had teh emulator ported to it.

While trying to understand computer systems at the low levell even more, this was the best suggestion I got and its worth it.

I also do  say its very easy to implement, its just tedious to write all the instructions by hand.

### How to Build Yours
So if you intrested in building this yourself, I cant possibly write a full guide in this readme. Its too long and techincal for me in this moment, but there are some great people who have done the hardwork of explaining and writing guides for this implementation.

This are teh same guide i read myself to succesfully write this;

1. Chip-8 design specification from Columbia University \- [Drive Version](https://drive.google.com/file/d/1cDfzGqk5WrdtT1BRcfdWQah-yblwveRF/view?usp=drive_link) or [Columbia Version](https://www.cs.columbia.edu/~sedwards/classes/2016/4840-spring/designs/Chip8.pdf)  
2. Austin Morlan chip-8 emulator [guide](https://austinmorlan.com/posts/chip8_emulator)  
3. Guide to making a chip-8 emulator from [Tvil](https://tobiasvl.github.io/blog/write-a-chip-8-emulator)

### Try this Emulator Yourself
To try this emulator, hae the nessecary rust toolchain installed on your machine.

```bash
cargo run ./path-to-from
# Example:
# cargo run ../chip8/roms/5-quirks.ch8
```

You can add more roms as you wish and enjoy.

Find more roms here: https://github.com/kripod/chip8-roms They have so mcuh, infact too much roms here.


### Lets Connect and Discuss
Yeah, I would like to connect and have discssions with anyone intrested in such. Just check my profile I guess.
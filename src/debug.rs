use crate::chunks::{Chunk};

pub fn disassemble_chunk(chunk : &Chunk, name : &str) {
    println!("== {} ==", name);

    let mut offset = 0;
    while offset < chunk.get_code().len() {
        offset = disassemble_instruction(chunk, offset);
    }

}

pub fn disassemble_instruction(chunk : &Chunk, offset: usize) -> usize {
    let Some(code) = chunk.get_code().get(offset) else {
        return 0
    };

    if offset > 0 && chunk.get_lines().get(offset) == chunk.get_lines().get(offset - 1) {
        print!("{:04x}  |", code);
        print!(" ");
    } else {
        print!("{:04x} {} ", code, chunk.get_lines().get(offset).unwrap());
    }

    match code {
        0x00 => simple_instruction("OP_RETURN", offset),
        0x01 => constant_instruction("OP_CONSTANT", offset, chunk),
        0x02 => simple_instruction("OP NEGATE", offset),
        0x03 => simple_instruction("OP ADD", offset),
        0x04 => simple_instruction("OP SUB", offset),
        0x05 => simple_instruction("OP MULT", offset),
        0x06 => simple_instruction("OP DIVIDE", offset),
        _ => {
            println!("Unknown opcode {:?}", code);
            return offset + 1;
        }
    }
}

fn constant_instruction(name : &str, offset : usize, chunk : &Chunk) -> usize {
    let constant = chunk.get_code().get(offset + 1).unwrap();

    println!("{} {} {}", name, constant, chunk.get_values().get(*constant as usize).unwrap());

    offset + 2
}

fn simple_instruction(name : &str, offset : usize) -> usize {
    println!("{}", name);

    offset + 1
}

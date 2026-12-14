use crate::chunks::{Chunk, Value};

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
        print!("{:04x} |", code);
        print!(" ");
    } else {
        print!("{:04x} {} ", code, chunk.get_lines().get(offset).unwrap());
    }

    match code {
        0x00 => simple_instruction("OP_RETURN", offset),
        0x01 => constant_instruction("OP_CONSTANT", offset, chunk),
        0x02 => simple_instruction("OP_NEGATE", offset),
        0x03 => simple_instruction("OP_ADD", offset),
        0x04 => simple_instruction("OP_SUB", offset),
        0x05 => simple_instruction("OP_MULT", offset),
        0x06 => simple_instruction("OP_DIVIDE", offset),
        0x07 => simple_instruction("OP_NIL", offset),
        0x08 => simple_instruction("OP_TRUTH", offset),
        0x09 => simple_instruction("OP_TC", offset),
        0x0a => simple_instruction("OP_BANG", offset),
        0x0b => simple_instruction("OP_EQUAL", offset),
        0x0c => simple_instruction("OP_GREATER", offset),
        0x0d => simple_instruction("OP_LESS", offset),
        0x0e => simple_instruction("OP_REDACT", offset),
        0x0f => simple_instruction("OP_POP", offset),
        0x10 => simple_instruction("OP_DEF_GLOBAL", offset),
        0x11 => simple_instruction("OP_GET_GLOBAL", offset),
        0x12 => simple_instruction("OP_SET_GLOBAL", offset),
        0x13 => byte_instruction("OP_GET_LOCAL", offset, chunk),
        0x14 => byte_instruction("OP_SET_LOCAL", offset, chunk),
        0x15 => jump_instruction("OP_JUMP_FALSE",1, offset, chunk),
        0x16 => jump_instruction("OP_JUMP", 1, offset, chunk),
        0x17 => jump_instruction("OP_LOOP", -1, offset, chunk),
        0x18 => byte_instruction("OP_CALL", offset, chunk),
        0x19 => {
            let mut offset = offset + 1;
            let constant = chunk.get_code().get(offset).unwrap();
            offset += 1;
            println!("OP_CLOSURE {}", constant);

            let func = chunk.get_values().get(*constant as usize).unwrap();
            match func {
                Value::Closure(func) => {
                    for i in 0..func.get_up() {
                        let is_local = chunk.get_code().get(offset);
                        offset += 1;
                        let index = chunk.get_code().get(offset);
                        offset += 1;

                        let t = {
                            if *is_local.unwrap() == 1u8 {
                                "local"
                            } else {
                                "upval"
                            }
                        };

                        println!("{} | {} {}", offset - 2, t, index.unwrap())
                    }
                },
                _=> panic!()
            };

            offset
        }
        0x1a => byte_instruction("OP_GETUP", offset, chunk),
        0x1b => byte_instruction("OP_SETUP", offset, chunk),
        0x1c => simple_instruction("OP_CLOSEUP", offset),
        0x1d => constant_instruction("OP_CLASS", offset, chunk),
        0x1e => constant_instruction("OP_GET_PROPERTY", offset, chunk),
        0x1f => constant_instruction("OP_SET_PROPERTY", offset, chunk),
        0x20 => constant_instruction("OP_METHOD", offset, chunk),
        0x21 => invoke_instruction("OP_INVOKE", offset, chunk),
        0x22 => simple_instruction("OP_INHERIT", offset),
        0x23 => constant_instruction("OP_GET_SUPER", offset, chunk),
        _ => {
            println!("Unknown opcode {:?}", code);
            return offset + 1;
        }

    }
}

fn invoke_instruction(name : &str, offset : usize, chunk : &Chunk) -> usize {
    let constant = chunk.get_code()[offset + 1];
    let arg_count = chunk.get_code()[offset + 2];
    println!("{} {} {}", name, arg_count, constant);
    println!("{}", chunk.get_values()[constant as usize]);

    return offset + 3
}

fn byte_instruction(name : &str, offset : usize, chunk : &Chunk) -> usize {
    let Some(slot) = chunk.get_code().get(offset + 1) else {
        panic!("Could not find slot")
    };

    println!("{} {}", name, slot);
    offset + 2
}

fn jump_instruction(name : &str, sign : isize, offset : usize, chunk : &Chunk) -> usize {
    let mut jump = (chunk.get_code()[offset + 1] as usize) << 8;
    jump |= chunk.get_code()[offset + 2] as usize;

    println!("{} {} {}", name, offset, (offset as isize + 3 + sign * jump as isize));

    offset + 3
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

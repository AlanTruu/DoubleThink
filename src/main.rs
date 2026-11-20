use double_think::chunks::{Chunk, Instruction, Value};
use double_think::vm::VM;
use double_think::utils::{run_file, repl};
use std::env;

fn main() {
    let args : Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Running repl");
        repl();
    } else if args.len() == 2 {
        let path = &args[1];
        run_file(path.into());
    } else {
        println!("Usage: double_think [path]");
    }

    let mut vm = VM::new();

    let mut chunk = Chunk::new();
    let index = chunk.add_constant(Value::Number(1.2));
    chunk.write_chunk(Instruction::Constant as u8, 67);
    chunk.write_chunk(index as u8, 67);

    let index = chunk.add_constant(Value::Number(3.4));
    chunk.write_chunk(Instruction::Constant as u8, 123);
    chunk.write_chunk(index as u8, 123);

    chunk.write_chunk(Instruction::Add as u8, 123);

    let index = chunk.add_constant(Value::Number(5.6));
    chunk.write_chunk(Instruction::Constant as u8, 123);
    chunk.write_chunk(index as u8, 123);

    chunk.write_chunk(Instruction::Divide as u8, 123);
    chunk.write_chunk(Instruction::Negate as u8, 67);
    chunk.write_chunk(Instruction::Ret as u8, 67);



    // disassemble_chunk(&chunk, "test chunk");

    let chunk_ptr : *const Chunk  = &chunk;

    // vm.interpret(chunk_ptr);


}

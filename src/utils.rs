use std::{fs, io, path::PathBuf, process::ExitCode};
use crate::vm::InterpretResult;
use crate::vm::VM;

pub fn run_file(path : PathBuf) -> ExitCode  {
    let res = fs::read_to_string(&path);

    let Ok(source) = res else {
        eprintln!("Could not read file {}", path.display());
        return ExitCode::from(74)
    };

    let mut vm = VM::new();
    
    match vm.interpret(&source) {
        InterpretResult::CompileError => ExitCode::from(65),
        InterpretResult::RuntimeError => ExitCode::from(70),
        _ => ExitCode::SUCCESS
    }
}

pub fn repl() {
    loop {
        print!(">");
        let mut buf = String::new();
        let _n = io::stdin().read_line(&mut buf);

        let script = buf.trim();

        if script == "exit" {
            break
        }

        interpret(&buf);
    }
}

pub fn interpret(source : &str) -> InterpretResult {
    // compile(source);
    InterpretResult::Ok
}

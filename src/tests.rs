use std::assert_matches;
use crate::compiler::{Compiler};
use crate::scanner::init_scanner;
use crate::scanner::{TokenType};
use crate::vm::{InterpretResult, VM};




#[test]
fn test_scanner() {
    let test_line = "class Ministry; {truth}";
    let vec = init_scanner(test_line);

    assert_matches!(vec.get(0).unwrap().get_type(), TokenType::Class);
    assert_matches!(vec.get(1).unwrap().get_type(), TokenType::Identifier(_));
    assert_eq!(vec.len(), 6);
    println!("{:?}", vec);
}

#[test]
fn test_compiler() {
    let test_line = "1 + (3*4);";

    let compiler = Compiler::new(test_line, crate::compiler::FunctionType::Function);

    assert_eq!(compiler.get_token_count(), 8);
}

#[test]
fn test_vm() {
    let test_line = "1 + (3*4);";

    let mut vm = VM::new();

    assert_matches!(vm.interpret(test_line), InterpretResult::Ok)
}

#[test]
fn closure() {
    let test_line = "func outer() {
      var x = \"six\";
      func inner() {
        x = x + \"seven\";
      }
      inner();

      redact x;
    }
    outer();
";

    let mut vm = VM::new();

    assert_matches!(vm.interpret(test_line), InterpretResult::Ok)

}

use std::ptr;
use std::mem::discriminant;
use crate::chunks::{Chunk, Value};
use crate::compiler::Compiler;
use crate::debug::disassemble_instruction;

const STACK_MAX : usize = 256;

pub struct VM {
    chunk : *mut Chunk,
    ip : *const u8,
    base : *const u8,
    end : *const u8,
    stack : Vec<Value>, /* Stack of values */
}

impl VM {
    pub fn new() -> Self {
        Self {
            chunk : ptr::null_mut(),
            ip : ptr::null(),
            base : ptr::null(),
            end : ptr::null(),
            stack : Vec::with_capacity(STACK_MAX)
        }
    }

    pub fn clean_memory(&mut self) {
        if !self.chunk.is_null() {
            unsafe {
                drop(Box::from_raw(self.chunk));
                self.chunk = ptr::null_mut();
                self.ip = ptr::null();
                self.base = ptr::null();
                self.end = ptr::null();
            }
        }
    }

    /// Creates an empty chunk and passes it to the compiler,
    /// executes resulting bytecode.
    pub fn interpret(&mut self,  source : &str) -> InterpretResult {
        let chunk = Box::into_raw(Box::new(Chunk::new()));

        let mut compiler = Compiler::new(source);

        if !compiler.compile(chunk) {
            self.clean_memory();
            return InterpretResult::CompileError
        }

        unsafe {
            self.chunk = chunk;
            self.ip = (*chunk).get_code().as_ptr();
            self.base = self.ip;
            self.end = self.ip.add((*chunk).get_code().len());
        }

        let result = self.run();

        // Drop chunk and reset pointers
        self.clean_memory();

        result
    }

    pub fn run(&mut self) -> InterpretResult {
        loop {
            for val in &self.stack {
                println!("Stack slot [{}]", val)
            }

            // stack trace
            unsafe {
                disassemble_instruction(&*self.chunk, self.ip.offset_from(self.base) as usize);
            }

            let byte_or_none = self.read_byte();

            if let None = byte_or_none {
                break;
            }

            let byte = byte_or_none.unwrap();

            match byte {
                // return
                0x00 => {
                    let val_or_none = self.stack.pop();

                    if let Some(val) = val_or_none {
                        println!("{}", val);
                    }
                }
                // constant
                0x01 => {
                    let value_or_none = self.read_constant();

                    if let Some(value) = value_or_none {
                        let clone_value = value.clone();
                        self.stack.push(clone_value);
                    }
                }
                // negate
                0x02 => {
                    let value_or_none = self.stack.pop();

                    if let Some(Value::Number(f)) = value_or_none {
                        self.stack.push(Value::Number(-f));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Add
                0x03 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a + b));
                    } else if let Some(Value::String(s_2)) = b && let Some(Value::String(mut s_1)) = a {
                        s_1.push_str(&s_2);
                        self.stack.push(Value::String(s_1));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Sub
                0x04 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Number(a - b));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Mult
                0x05 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Number(a * b));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Divide
                0x06 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        if b == 0.0 {
                            return InterpretResult::RuntimeError
                        }

                        self.stack.push(Value::Number(a / b));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Nil
                0x07 => {
                    self.stack.push(Value::Nil);
                }
                // Truth
                0x08 => {
                    self.stack.push(Value::Bool(true));
                }
                // TC
                0x09 => {
                    self.stack.push(Value::Bool(false));
                }
                // Bang
                0x0a => {
                    if let Some(val) = self.stack.pop() {
                        println!("BANGING {}", val);
                        self.stack.push(Value::Bool(!is_truthy(&val)));
                    }
                }
                // equal
                0x0b => {
                    if let Some(val_b) = self.stack.pop() && let Some(val_a) = self.stack.pop() {
                        self.stack.push(Value::Bool(vals_equal(&val_a, &val_b)));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Greater
                0x0c => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Bool(a > b));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                // Less
                0x0d => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Bool(a < b));
                    } else {
                        return InterpretResult::RuntimeError
                    }
                }
                _ => return InterpretResult::RuntimeError
            }
        }
        InterpretResult::Ok
    }

    pub fn read_constant(&mut self) -> Option<&Value> {
        unsafe {
            let index_or_none = self.read_byte();

            if let Some(index) = index_or_none {
                (*self.chunk).get_values().get(index as usize)
            } else {
                None
            }
        }
    }

    pub fn read_byte(&mut self) -> Option<u8> {
        if !self.chunk.is_null() {
            unsafe {
                if self.ip == self.end {
                    return None
                }

                let byte = *self.ip;

                self.ip = self.ip.add(1);

                return Some(byte)
            }
        }
        None
    }
}

#[derive(Debug)]
pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError
}

fn is_truthy(val : &Value) -> bool {
    match val {
        Value::Nil => false,
        Value::Bool(false) => false,
        _=> true
    }
}

fn vals_equal(val_a : &Value, val_b : &Value) -> bool {
    if discriminant(val_a) != discriminant(val_b) {
        return false
    }

    match (val_a, val_b) {
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Nil, _) => true,
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::String(s_1), Value::String(s_2)) => s_1 == s_2,
        _ => false
    }
}

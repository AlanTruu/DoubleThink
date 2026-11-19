use std::ptr;

use crate::chunks::{Chunk, Value};
use crate::debug::disassemble_instruction;

const STACK_MAX : usize = 256;

pub struct VM {
    chunk : *const Chunk,
    ip : *const u8,
    base : *const u8,
    end : *const u8,
    stack : Vec<Value>, /* Stack of values */
}

impl VM {
    pub fn new() -> Self {
        Self {
            chunk : ptr::null(),
            ip : ptr::null(),
            base : ptr::null(),
            end : ptr::null(),
            stack : Vec::with_capacity(STACK_MAX)
        }
    }

    pub fn interpret(&mut self, chunk : *const Chunk) -> InterpretResult {
        if !chunk.is_null() {
            self.chunk = chunk;

            // initialize instruction pointer and end pointer
            unsafe {
                self.ip = (*chunk).get_code().as_ptr();
                self.base = self.ip;
                self.end = self.ip.add((*chunk).get_code().len())
            }

            self.run()
        } else {
            InterpretResult::RuntimeError
        }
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
                0x00 => {
                    let val_or_none = self.stack.pop();

                    if let Some(val) = val_or_none {
                        println!("{}", val);
                    }
                }
                0x01 => {
                    let value_or_none = self.read_constant();

                    if let Some(value) = value_or_none {
                        let clone_value = value.clone();
                        self.stack.push(clone_value);
                    }
                }
                0x02 => {
                    let value_or_none = self.stack.pop();

                    if let Some(Value::Number(f)) = value_or_none {
                        self.stack.push(Value::Number(-f));
                    }
                }
                0x03 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Number(a + b));
                    }
                }
                0x04 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Number(a - b));
                    }
                }
                0x05 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Number(a * b));
                    }
                }
                0x06 => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        if b == 0.0 {
                            return InterpretResult::RuntimeError
                        }

                        self.stack.push(Value::Number(a / b));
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

pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError
}

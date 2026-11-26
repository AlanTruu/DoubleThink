use std::ptr;
use std::mem::discriminant;
use ustr::{Ustr, UstrMap, ustr};
use crate::chunks::{Chunk, Value};
use crate::compiler::Compiler;
use crate::debug::disassemble_instruction;
use crate::vm::InterpretResult::RuntimeError;

const STACK_MAX : usize = 256;
const DEBUG : bool = true;

pub struct VM {
    chunk : *mut Chunk,
    ip : *const u8,
    base : *const u8,
    end : *const u8,
    stack : Vec<Value>, /* Stack of values */
    globals : UstrMap<Value>
}

impl VM {
    pub fn new() -> Self {
        Self {
            chunk : ptr::null_mut(),
            ip : ptr::null(),
            base : ptr::null(),
            end : ptr::null(),
            stack : Vec::with_capacity(STACK_MAX),
            globals : UstrMap::default()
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
            if DEBUG {
                for val in &self.stack {
                    println!("Stack slot [{}]", val)
                }
            }


            // stack trace
            unsafe {
                if DEBUG {
                    disassemble_instruction(&*self.chunk, self.ip.offset_from(self.base) as usize);
                }
            }

            let (byte_or_none, offset) = self.read_byte();

            let index_or_none = unsafe {
                (*self.chunk).get_lines().get(offset)
            };

            // search for line number given byte offset
            let index = match index_or_none {
                Some(idx) => *idx,
                _=> 99
            };

            if let None = byte_or_none {
                break;
            }

            let byte = byte_or_none.unwrap();

            match byte {
                // return
                0x00 => {
                    return InterpretResult::Ok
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
                        return InterpretResult::RuntimeError("No value to pop", index)
                    }
                }
                // Add
                0x03 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a + b));
                    } else if let Some(Value::String(s_2)) = b && let Some(Value::String(s_1)) = a {
                        let mut new_string = s_1.as_str().to_owned();
                        new_string.push_str(&s_2);
                        self.stack.push(Value::String(Ustr::from(&new_string)));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot add values of differing types", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to add", index)
                    }
                }
                // Sub
                0x04 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a - b));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot subtract values", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to subtract", index)
                    }
                }
                // Mult
                0x05 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a * b));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot multiply values of differing types", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to multiply", index)
                    }
                }
                // Divide
                0x06 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        if b == 0.0 {
                            return InterpretResult::RuntimeError("Cannot divide by 0", index)
                        }

                        self.stack.push(Value::Number(a / b));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot divide values of differing types", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to divide", index);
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
                        return InterpretResult::RuntimeError("No values to compare", index)
                    }
                }
                // Greater
                0x0c => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Bool(a > b));
                    } else {
                        return InterpretResult::RuntimeError("No values to compare", index)
                    }
                }
                // Less
                0x0d => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Bool(a < b));
                    } else {
                        return InterpretResult::RuntimeError("No values to compare", index)
                    }
                }
                // redact
                0x0e => {
                    if let Some(val) = self.stack.pop() {
                        println!("{}", val)
                    } else {
                        println!("");
                    }
                }
                // Pop
                0x0f => {
                    self.stack.pop();
                }
                // Define Global
                0x10 => {
                    let Some(Value::Identifier(i)) = self.read_constant() else {
                        panic!("Expected identifier in constants")
                    };

                    let key = ustr(i);
                    let val = self.stack.pop().unwrap();
                    self.globals.insert(key, val);
                }
                // Get Global
                0x11 => {
                    let Some(Value::Identifier(i)) = self.read_constant() else {
                        panic!("Expected identifier in constants")
                    };

                    let key = ustr(i);

                    if let Some(val) = self.globals.get(&key) {
                        self.stack.push(val.clone());
                    } else {
                        return RuntimeError("Undefined variable", index)
                    }
                }
                // Set Global
                0x12 => {
                    let Some(Value::Identifier(i)) = self.read_constant() else {
                        panic!("Expected identifier in constants")
                    };

                    let key = ustr(i);
                    let Some(val) = self.stack.pop() else {
                        return InterpretResult::RuntimeError("No value to assign", index)
                    };

                    if let Some(_old_value) = self.globals.get(&key) {
                        self.globals.insert(key, val);
                    } else {
                        return InterpretResult::RuntimeError("Undefined variable", index)
                    }
                }
                // Get Local
                0x13 => {
                    let (byte_or_none, _) = self.read_byte();

                    let Some(byte) = byte_or_none else {
                        return InterpretResult::RuntimeError("No bytes to read", index)
                    };

                    let Some(value) = self.stack.get(byte as usize) else {
                        return InterpretResult::RuntimeError("No local value to read from stack", index)
                    };

                    self.stack.push(value.clone());
                }
                // Set Local
                0x14 => {
                    let (byte_or_none, _) = self.read_byte();

                    let Some(byte) = byte_or_none else {
                        return InterpretResult::RuntimeError("No bytes to read", index)
                    };

                    let top = self.stack.last().unwrap().clone();

                    self.stack[byte as usize] = top;
                }
                // Jump if false
                0x15 => {
                    let Some(short) = self.read_short() else {
                        return InterpretResult::RuntimeError("Could not read short", index)
                    };

                    if !is_truthy(self.stack.last().unwrap()) {
                        unsafe {
                            self.ip = self.ip.add(short as usize);
                        }
                    }
                }
                // Jump
                0x16 => {
                    let Some(short) = self.read_short() else {
                        return InterpretResult::RuntimeError("Could not read short", index)
                    };

                    unsafe {
                        self.ip = self.ip.add(short as usize);
                    }
                }
                // loop
                0x17 => {
                    let Some(offset) = self.read_short() else {
                        return InterpretResult::RuntimeError("Could not read short", index)
                    };

                    unsafe {
                        self.ip = self.ip.sub(offset as usize);
                    }
                }
                _ => return InterpretResult::RuntimeError("No bytes", 0)
            }
        }
        InterpretResult::Ok
    }

    pub fn read_constant(&mut self) -> Option<&Value> {
        unsafe {
            let index_or_none = self.read_byte();

            if let (Some(index), _) = index_or_none {
                (*self.chunk).get_values().get(index as usize)
            } else {
                None
            }
        }
    }

    /// Returns a byte and its line number
    pub fn read_byte(&mut self) -> (Option<u8>, usize) {
        if !self.chunk.is_null() {
            unsafe {
                if self.ip == self.end {
                    return (None, 0)
                }

                let index = self.ip.offset_from(self.base) as usize;

                let byte = *self.ip;

                self.ip = self.ip.add(1);

                return (Some(byte), index)
            }
        }
        (None, 0)
    }

    pub fn read_short(&mut self) -> Option<u16> {
        unsafe {
            if self.ip == self.end {
                return None
            }

            self.ip = self.ip.add(2);

            let short : u16 = u16::from((*(self.ip.sub(2)) as u16) << 8u8 | *(self.ip.sub(1)) as u16);

            Some(short)
        }
    }
}

#[derive(Debug)]
pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError(&'static str, usize)
}

fn is_truthy(val : &Value) -> bool {
    match val {
        Value::Nil | Value::Bool(false) => false,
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

pub fn report_runtime_err(err : &InterpretResult) {
    if let InterpretResult::RuntimeError(msg, line) = err {
        eprintln!("[line {}] Runtime error : {}", line, msg);
    }
}

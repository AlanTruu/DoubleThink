use ustr::Ustr;
use std::fmt::Debug;
use crate::chunks::{Chunk, Value};

#[derive(Debug, Clone)]
pub struct ObjFunction {
    arity : u8,
    chunk : Chunk,
    name : Ustr
}

impl ObjFunction {
    /// Create a new function object with arity and name.
    pub fn new(arity : u8, name : Ustr) -> Self {
        Self {
            arity,
            chunk : Chunk::new(),
            name
        }
    }

    pub fn with_chunk(arity : u8, name : Ustr, chunk : Chunk) -> Self  {
        Self {
            arity,
            chunk,
            name
        }
    }

    pub fn get_constants(&self) -> &Vec<Value> {
        self.chunk.get_values()
    }

    pub fn get_code(&self) -> &Vec<u8> {
        self.chunk.get_code()
    }

    pub fn get_lines(&self) -> &Vec<usize> {
        self.chunk.get_lines()
    }

    pub fn set_arity(&mut self, new_arity : u8) {
        self.arity = new_arity;
    }

    pub fn set_name(&mut self, new_name :  Ustr) {
        self.name = new_name;
    }

    pub fn get_arity(&self) -> u8 {
        self.arity
    }

    pub fn get_name(&self) -> Ustr {
        self.name
    }

    pub fn get_chunk(&self) -> &Chunk {
        &self.chunk
    }

    pub fn get_chunk_mut(&mut self) -> &mut Chunk {
        &mut self.chunk
    }
}

pub trait NativeFn : Debug {
    fn call(&self, base_ptr : *mut Value) -> Value;
    fn get_arity(&self) -> u8;
}

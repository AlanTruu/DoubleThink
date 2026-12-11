use ustr::Ustr;
use std::fmt::Debug;
use std::ptr::null_mut;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::compiler::{MAX_UPS, UpVal};
use crate::vm::ObjUp;
use crate::chunks::{Chunk, Value};

#[derive(Debug, Clone)]
pub struct ObjFunction {
    arity : u8,
    up_count : u8,
    chunk : Chunk,
    name : Ustr
}

#[derive(Debug, Clone)]
pub struct ClosureObj {
    arity : u8,
    up_count : u8,
    chunk : Chunk,
    name : Ustr,
    up_vals : *mut *mut ObjUp,
    up_vector : Vec<*mut ObjUp>, // Required for the up_vals pointer to point to valid memory
}


impl ObjFunction {
    /// Create a new function object with arity and name.
    pub fn new(arity : u8, name : Ustr) -> Self {
        Self {
            arity,
            up_count : 0,
            chunk : Chunk::new(),
            name
        }
    }

    pub fn to_closure(&self) -> ClosureObj {
        let mut vector = vec![null_mut(); MAX_UPS as usize];
        ClosureObj {
            arity : self.arity,
            up_count : self.up_count,
            chunk : self.chunk.clone(),
            name : self.name,
            up_vals : vector.as_mut_ptr(),
            up_vector : vector
        }
    }

    pub fn with_chunk(arity : u8, name : Ustr, chunk : Chunk) -> Self  {
        Self {
            arity,
            up_count : 0,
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

    pub fn set_up_values(&mut self, up : u8) {
        self.up_count = up;
    }

    pub fn add_up(&mut self) {
        self.up_count += 1;
    }

    pub fn get_up(&self) -> u8 {
        self.up_count
    }
}

pub trait NativeFn : Debug {
    fn call(&self, base_ptr : *mut Value) -> Value;
    fn get_arity(&self) -> u8;
}

impl ClosureObj {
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

    pub fn set_up_values(&mut self, up : u8) {
        self.up_count = up;
    }

    pub fn add_up(&mut self) {
        self.up_count += 1;
    }

    pub fn get_up(&self) -> u8 {
        self.up_count
    }

    pub fn get_ups(&self) -> *mut *mut ObjUp {
        self.up_vals
    }
}

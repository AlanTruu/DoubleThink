use std::{fmt, rc::Rc, cell::RefCell};
use ustr::Ustr;
use crate::object::{ClosureObj, NativeFn, ObjFunction};
use crate::native::Native;
use crate::class::{BoundMethod, Class, ClassInstance};


pub const DEFAULT_CAPACITY : usize = 8;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum Instruction {
    Ret = 0x00,
    Constant = 0x01,
    Negate = 0x02,
    Add = 0x03,
    Sub = 0x04,
    Mult = 0x05,
    Divide = 0x06,
    Nil = 0x07,
    Truth = 0x08,
    Tc = 0x09,
    Not = 0x0a,
    Equal = 0x0b,
    Greater = 0x0c,
    Less = 0x0d,
    Redact = 0x0e,
    Pop = 0x0f,
    DefGlobal = 0x10,
    GetGlobal = 0x11,
    SetGlobal = 0x12,
    GetLocal = 0x13,
    SetLocal = 0x14,
    JumpFalse = 0x15,
    Jump = 0x16,
    Loop = 0x17,
    Call = 0x18,
    Closure = 0x19,
    GetUp = 0x1a,
    SetUp = 0x1b,
    CloseUp = 0x1c,
    Class = 0x1d,
    GetProperty = 0x1e,
    SetProperty = 0x1f,
    Method = 0x20,
    Invoke = 0x21,
    Inherit = 0x22,
    GetSuper = 0x23,
}

#[derive(Clone, Debug)]
pub enum Value {
    Number(f64),
    Bool(bool),
    Nil,
    String(Ustr),
    Identifier(Ustr),
    Function(Rc<ObjFunction>),
    NativeFunction(Rc<Native>),
    Closure(Rc<ClosureObj>),
    Class(Rc<RefCell<Class>>),
    CInstance(Rc<RefCell<ClassInstance>>),
    Bound(Rc<BoundMethod>)
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::Bool(true) => write!(f, "truth"),
            Value::Bool(false) => write!(f, "thoughtCrime"),
            Value::Nil => write!(f, "Nil"),
            Value::String(s) => write!(f, "{}", s),
            Value::Identifier(u) => write!(f, "{}", u),
            Value::Function(func) => write!(f, "{}", func.get_name()),
            Value::NativeFunction(_) => write!(f, "<native fn>"),
            Value::Closure(closure) => write!(f, "<Closure {}>", closure.get_name()),
            Value::Class(class) => write!(f, "Ministry of {}", class.borrow().get_name()),
            Value::CInstance(instance) => write!(f, "{} instance", instance.borrow().get_name()),
            Value::Bound(bound) => write!(f, "{:?} instance", bound),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Chunk {
    code : Vec<u8>,
    values : Vec<Value>,
    lines : Vec<usize>,
}

impl Chunk {
    pub fn new() -> Self {
        Chunk {
            code : Vec::with_capacity(DEFAULT_CAPACITY),
            values : Vec::with_capacity(DEFAULT_CAPACITY),
            lines : Vec::with_capacity(DEFAULT_CAPACITY),
        }
    }

    pub fn get_code(&self) -> &Vec<u8> {
        &self.code
    }

    pub fn get_values(&self) -> &Vec<Value> {
        &self.values
    }

    pub fn get_lines(&self) -> &Vec<usize> {
        &self.lines
    }

    pub fn get_code_mut(&mut self) -> &mut Vec<u8> {
        &mut self.code
    }

    pub fn write_chunk(&mut self, byte : u8, line : usize) {
        self.code.push(byte);
        self.lines.push(line);
    }

    /// Pushes a constant value and returns its index.
    pub fn add_constant(&mut self, value : Value) -> usize {
        self.values.push(value);

        self.values.len() - 1
    }
}

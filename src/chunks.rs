use std::fmt;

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
    Divide = 0x06
}

#[derive(Clone, Debug)]
pub enum Value {
    Number(f64)
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n)
        }
    }
}

pub struct Chunk {
    code : Vec<u8>,
    values : Vec<Value>,
    lines : Vec<usize>
}

impl Chunk {
    pub fn new() -> Self {
        Chunk {
            code : Vec::with_capacity(DEFAULT_CAPACITY),
            values : Vec::with_capacity(DEFAULT_CAPACITY),
            lines : Vec::with_capacity(DEFAULT_CAPACITY)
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

    pub fn write_chunk(&mut self, byte : u8, line : usize) {
        self.code.push(byte);
        self.lines.push(line);
    }

    pub fn add_constant(&mut self, value : Value) -> usize {
        self.values.push(value);

        self.values.len() - 1
    }
}

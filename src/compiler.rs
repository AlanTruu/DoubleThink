use ustr::ustr;

use crate::chunks::{Chunk, Instruction, Value};
use crate::debug::disassemble_chunk;
use crate::scanner::init_scanner;
use crate::scanner::{Token, TokenType};
use std::vec::IntoIter;
use std::iter::Peekable;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;

static HAS_ERROR : AtomicBool = AtomicBool::new(false);

type Rule = (Option<fn(&mut Peekable<IntoIter<Token>>, *mut Chunk, &Token, bool)>, Option<fn(&mut Peekable<IntoIter<Token>>, *mut Chunk, &Token, bool)>, Precedence);

const RULES : [Rule ; 40] = [
    (Some(grouping), None, Precedence::None), // left paren
    (None, None, Precedence::None), // right paren
    (None, None, Precedence::None), // left brace
    (None, None, Precedence::None), // right brace
    (None, None, Precedence::None), // comma
    (None, None, Precedence::None), // dot
    (Some(unary), Some(binary), Precedence::Term), // minus
    (None, Some(binary), Precedence::Term), // plus
    (None, None, Precedence::None), //semicolon
    (None, Some(binary), Precedence::Factor), // slash
    (None, Some(binary), Precedence::Factor), // star
    (Some(unary), None, Precedence::None), // bang
    (None, Some(binary), Precedence::Equality), // bang equal
    (None, None, Precedence::None), // equal
    (None, Some(binary), Precedence::Equality), // equal equal
    (None, Some(binary), Precedence::Comparison), // greater
    (None, Some(binary), Precedence::Comparison), // greater equal
    (None, Some(binary), Precedence::Comparison), // less
    (None, Some(binary), Precedence::Comparison), // less equal
    (Some(variable), None, Precedence::None), // identifier
    (Some(string), None, Precedence::None), // string
    (Some(number), None, Precedence::None), // number
    (None, None, Precedence::None), // and
    (None, None, Precedence::None), // class
    (None, None, Precedence::None), // otherwise
    (Some(literal), None, Precedence::None), // thoughtCrime
    (None, None, Precedence::None), // for
    (None, None, Precedence::None), // func
    (None, None, Precedence::None), // on
    (Some(literal), None, Precedence::None), // Nil
    (None, None, Precedence::None), // or
    (None, None, Precedence::None), // redact
    (None, None, Precedence::None), // return
    (None, None, Precedence::None),// super
    (None, None, Precedence::None), // this
    (Some(literal), None, Precedence::None), // truth
    (None, None, Precedence::None), // Var
    (None, None, Precedence::None), //While
    (None, None, Precedence::None), // Error
    (None, None, Precedence::None), // EOF
];

pub struct Compiler {
    pub tokens :  Peekable<std::vec::IntoIter<Token>>,
}


impl Compiler {
    pub fn new(source : &str) -> Self {
        Self {
            tokens : init_scanner(source).into_iter().peekable()
        }
    }

    pub fn print(&self) {
        println!("Tokens: {:?}", self.tokens);
    }

    pub fn get_token_count(&self) -> usize {
        self.tokens.len()
    }

    pub fn compile(&mut self, chunk : *mut Chunk) -> bool {
        loop {
            if let None = self.tokens.peek() {
                break;
            }

            declaration(&mut self.tokens, chunk);
        }

        self.end_compiler(chunk);
        !HAS_ERROR.load(Relaxed)
    }

    fn end_compiler(&mut self, chunk : *mut Chunk) {
        emit_byte(chunk, Instruction::Ret as u8, 67);
        unsafe {
            disassemble_chunk(&*chunk, "DEBUG CHUNK");
        }

    }
}

fn expression(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk) {
    parse_precedence(tokens, chunk, Precedence::Assignment);
}

fn declaration(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk) {
    if let Some(var_token) = tokens.next_if(|tok| if let TokenType::Var = tok.get_type() {true} else {false}) {
        var_declaration(tokens, chunk, &var_token);
    } else {
        statement(tokens, chunk);
    }


    if HAS_ERROR.load(Relaxed) {
        synchronize(tokens);
    }
}

fn var_declaration(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, var_token : &Token) {
    let Some(global) = tokens.next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
        error_at(var_token, "expect variable name");
        return
    };

    let index = make_constant(chunk, Value::Identifier(ustr(global.get_lexeme())));

    if let Some(_equal_token) = tokens.next_if(|tok| if let TokenType::Equal = tok.get_type() {true} else {false}) {
        expression(tokens, chunk);
    } else {
        emit_byte(chunk, Instruction::Nil as u8, var_token.get_line());
    }

    let Some(_semicolon) = tokens.next_if(|tok| if let TokenType::Semicolon = tok.get_type() {true} else {false}) else {
        error_at(var_token, "expect ';' after variable declaration");
        return
    };

    emit_bytes(chunk, Instruction::DefGlobal as u8, index, var_token.get_line());
}

fn synchronize(tokens : &mut Peekable<std::vec::IntoIter<Token>>) {
    // reset error flag
    HAS_ERROR.store(false, Relaxed);

    while let Some(token) = tokens.next() {
        if let TokenType::Semicolon = token.get_type() {
            return
        }

        if let Some(token) = tokens.peek() {
            match token.get_type() {
                TokenType::Class | TokenType::Func | TokenType::Var | TokenType::For | TokenType::On | TokenType::While
                | TokenType::Redact | TokenType::Return => return,
                _=> ()
            }
        }
    }
}

fn statement(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk) {
    if let Some(redact_token) = tokens.next_if(|tok| if let TokenType::Redact = tok.get_type() {true} else {false}) {
        redact_statement(tokens, chunk, &redact_token);
    } else {
        expression_statement(tokens, chunk);
    }
}

fn expression_statement(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk) {
    expression(tokens, chunk);

    if let Some(semicolon) = tokens.next_if(|tok| if let TokenType::Semicolon = tok.get_type() {true} else {false}) {
        emit_byte(chunk, Instruction::Pop as u8, semicolon.get_line());
    } else if let Some(token) = tokens.peek() {
        error_at(token, "Expected semicolon after expression statement");
    }

}

fn redact_statement(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, redact_token : &Token) {
    expression(tokens, chunk);

    let Some(_semicolon) = tokens.next_if(|tok| if let TokenType::Semicolon = tok.get_type() {true} else {false}) else {
        error_at(redact_token, "expected ';' after value");
        return
    };

    emit_byte(chunk, Instruction::Redact as u8, redact_token.get_line());
}

fn unary(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, operator : &Token, _can_assign : bool) {
    parse_precedence(tokens, chunk, Precedence::Unary);

    match operator.get_type() {
        TokenType::Minus => emit_byte(chunk, Instruction::Negate as u8, operator.get_line()),
        TokenType::Bang => emit_byte(chunk, Instruction::Not as u8, operator.get_line()),
        _ => todo!()
    }
}

fn grouping(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, token : &Token, _can_assign : bool) {
    expression(tokens, chunk);

    if let None = tokens.next_if(|token| if let TokenType::RightParen = token.get_type() {true} else {false}) {
        error_at(&token, "Expected closing ')'");
    }
}

fn binary(tokens :&mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, operator : &Token, _can_assign : bool) {
    let precedence = get_rule(operator.get_type()).2;

    let precedence = Precedence::try_from(precedence as u8 + 1u8).unwrap();

    // Consumes the next token after the operator
    parse_precedence(tokens, chunk, precedence);

    match operator.get_type() {
        TokenType::Plus => emit_byte(chunk, Instruction::Add as u8, operator.get_line()),
        TokenType::Minus => emit_byte(chunk, Instruction::Sub as u8, operator.get_line()),
        TokenType::Star => emit_byte(chunk, Instruction::Mult as u8, operator.get_line()),
        TokenType::Slash => emit_byte(chunk, Instruction::Divide as u8, operator.get_line()),
        TokenType::BangEqual => emit_bytes(chunk, Instruction::Equal as u8, Instruction::Not as u8, operator.get_line()),
        TokenType::EqualEqual => emit_byte(chunk, Instruction::Equal as u8, operator.get_line()),
        TokenType::Greater => emit_byte(chunk, Instruction::Greater as u8, operator.get_line()),
        TokenType::GreaterEqual => emit_bytes(chunk, Instruction::Less as u8, Instruction::Not as u8, operator.get_line()),
        TokenType::Less => emit_byte(chunk, Instruction::Less as u8, operator.get_line()),
        TokenType::LessEqual => emit_bytes(chunk, Instruction::Greater as u8, Instruction::Not as u8, operator.get_line()),
        _ => return
    }
}

fn literal(_tokens :&mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, token : &Token, can_assign : bool) {
    match token.get_type() {
        TokenType::ThoughtCrime => emit_byte(chunk, Instruction::Tc as u8, token.get_line()),
        TokenType::Nil => emit_byte(chunk, Instruction::Nil as u8, token.get_line()),
        TokenType::Truth => emit_byte(chunk, Instruction::Truth as u8, token.get_line()),
        _ => return
    }
}

/// Used to call function pointers for prefix and infix functions
fn parse_precedence(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, precedence : Precedence) {
    // most likely begins by popping from tokens and receiving an element such as '(' or 'number'
    let Some(mut item) = tokens.next() else {
        return
    };

    if let TokenType::Error = item.get_type() {
        error_at(&item, "Something went wrong");
    }

    let prefix_rule = get_rule(item.get_type()).0;

    if let None = prefix_rule {
        error_at(&item, "Expected expression");
        return
    }

    let prefix_func = prefix_rule.unwrap();

    let can_assign = precedence <= Precedence::Assignment;

    prefix_func(tokens, chunk, &mut item, can_assign);

    while let Some(item) = tokens.peek() {
        // DEBUGGING!
        // let new_rule = get_rule(token.get_type()).2;
        // println!("Current rule {:?} vs New rule {:?}", precedence, new_rule);

        if precedence as u8 <= (get_rule(item.get_type()).2 as u8) {
            let mut token = tokens.next().unwrap();

            if let Some(infix_func) = get_rule(token.get_type()).1 {
                // DEBUGGING!
                // println!("For token {:?} with precedence {:?} got infix_func {:?} with token {:?}", item, precedence, infix_func, token);
                infix_func(tokens, chunk, &mut token, can_assign);

                if let TokenType::Equal = token.get_type() && can_assign {
                    error_at(&token, "Invalid assignment target");
                }
            }
        } else {
            break
        }
    }
}

pub fn error_at(token : &Token, message : &'static str) {

    // skip error reporting if the compiler has already detected an error
    if !HAS_ERROR.load(Relaxed) {
        HAS_ERROR.swap(true, Relaxed);
    } else {
        return
    }

    eprintln!("[line {}] Error at {} : {}", token.get_line(), token.get_lexeme(), message);

    if let TokenType::EoF = token.get_type() {
        eprint!(" at end")
    } else if let TokenType::Error = token.get_type() {

    } else {
        eprint!(" at {}", token.get_lexeme())
    }
}

fn string(_tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, token : &Token, can_assign : bool) {
    if let TokenType::String(s) = token.get_type() {
        emit_constant(chunk, Value::String(s.clone()), token.get_line());
    }
}

fn variable(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, token : &Token, can_assign : bool) {
    named_variable(tokens, chunk, token, can_assign)
}

fn named_variable(tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, name : &Token, can_assign : bool) {
    let index = make_constant(chunk, Value::Identifier(ustr(name.get_lexeme())));

    if let Some(equal_token) = tokens.next_if(|tok| if let TokenType::Equal = tok.get_type() {true} else {false}) && can_assign {
        expression(tokens, chunk);
        emit_bytes(chunk, Instruction::SetGlobal as u8, index, name.get_line());
    } else {
        emit_bytes(chunk, Instruction::GetGlobal as u8, index, name.get_line());
    }
}

fn number(_tokens : &mut Peekable<std::vec::IntoIter<Token>>, chunk : *mut Chunk, token : &Token, can_assign : bool) {
    if let TokenType::Number(n) = token.get_type() {
        emit_constant(chunk, Value::Number(n.clone()), token.get_line());
    }
}

fn emit_byte(chunk : *mut Chunk, byte : u8, line : usize) {
    if !chunk.is_null() {
        unsafe {
            (*chunk).write_chunk(byte, line);
        }
    }
}

pub fn emit_bytes(chunk : *mut Chunk, byte_1 : u8, byte_2 : u8, line : usize) {
    emit_byte(chunk, byte_1, line);
    emit_byte(chunk, byte_2, line);
}

fn emit_constant(chunk : *mut Chunk, value : Value, line : usize) {
    emit_bytes(chunk, Instruction::Constant as u8, make_constant(chunk, value), line);
}

fn make_constant(chunk : *mut Chunk, value : Value) -> u8 {
    unsafe {
        let index = (*chunk).add_constant(value);

        if index as u8 > u8::MAX {
            panic!("Too many constants in one chunk")
        }

        index as u8
    }
}

pub fn get_rule(t : &TokenType) -> &Rule {
    &RULES[t.get_index() as usize]
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Precedence {
    None,
    Assignment,
    Or,
    And,
    Equality,
    Comparison,
    Term,
    Factor,
    Unary,
    Call,
    Primary
}

impl TryFrom<u8> for Precedence {
    type Error = u8;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Precedence::None),
            0x01 => Ok(Precedence::Assignment),
            0x02 => Ok(Precedence::Or),
            0x03 => Ok(Precedence::And),
            0x04 => Ok(Precedence::Equality),
            0x05 => Ok(Precedence::Comparison),
            0x06 => Ok(Precedence::Term),
            0x07 => Ok(Precedence::Factor),
            0x08 => Ok(Precedence::Unary),
            0x09 => Ok(Precedence::Call),
            0x0a => Ok(Precedence::Primary),
            _=> todo!()
        }
    }

}

use crate::chunks::{Chunk, Instruction, Value};
use crate::object::ObjFunction;
use crate::scanner::init_scanner;
use crate::scanner::{Token, TokenType};
use ustr::{Ustr, ustr};
use std::error;
use std::iter::Peekable;
use std::ops::Index;
use std::ptr::{self, null_mut};
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::vec::IntoIter;
use std::mem::{discriminant};
use std::rc::Rc;

static HAS_ERROR : AtomicBool = AtomicBool::new(false);
pub const MAX_UPS : u8 = 10;

type Rule = (Option<fn(&mut Compiler, *mut Chunk, &Token, bool)>, Option<fn(&mut Compiler, *mut Chunk, &Token, bool)>, Precedence);

const RULES : [Rule ; 40] = [
    (Some(grouping), Some(call), Precedence::Call), // left paren
    (None, None, Precedence::None), // right paren
    (None, None, Precedence::None), // left brace
    (None, None, Precedence::None), // right brace
    (None, None, Precedence::None), // comma
    (None, Some(dot), Precedence::Call), // dot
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
    (None, Some(and), Precedence::And), // And
    (None, None, Precedence::None), // Class
    (None, None, Precedence::None), // otherwise
    (Some(literal), None, Precedence::None), // thoughtCrime
    (None, None, Precedence::None), // for
    (None, None, Precedence::None), // func
    (None, None, Precedence::None), // on
    (Some(literal), None, Precedence::None), // Nil
    (None, Some(or), Precedence::Or), // or
    (None, None, Precedence::None), // redact
    (None, None, Precedence::None), // return
    (Some(super_), None, Precedence::None),// super
    (Some(this), None, Precedence::None), // this
    (Some(literal), None, Precedence::None), // truth
    (None, None, Precedence::None), // Var
    (None, None, Precedence::None), // While
    (None, None, Precedence::None), // Error
    (None, None, Precedence::None), // EOF
];

#[derive(Copy, Clone, Debug)]
pub enum FunctionType {
    Function,
    Script,
    Closure,
    Method,
    Initializer
}

pub struct Compiler {
    pub tokens : *mut Peekable<std::vec::IntoIter<Token>>,
    pub chunk : *mut Chunk,
    pub function : Option<Rc<ObjFunction>>,
    pub function_type : FunctionType,
    pub locals : Vec<Local>,
    pub scope_depth : usize,
    pub enclosing : *mut Compiler,
    pub func_up_count : u8,
    pub up_vals : [UpVal ; MAX_UPS as usize],
    pub class_compiler : *mut ClassCompiler,
    pub break_points : Vec<usize>,
}

#[derive(Debug)]
pub struct ClassCompiler {
    enclosing : *mut ClassCompiler,
    has_super : bool
}

#[derive(Copy, Clone, Debug)]
pub struct UpVal {
    index : u8,
    is_local : bool,
}

impl UpVal {
    pub fn new(index : u8, is_local : bool) -> Self {
        Self {
            index,
            is_local
        }
    }
}

impl Default for UpVal {
    fn default() -> Self {
        Self {
            index : 0,
            is_local : false
        }
    }
}

#[derive(Debug)]
pub struct Local {
    name : Ustr,
    depth : Option<usize>,
    is_captured : bool
}

impl Local {
    fn new(name : Ustr, depth : Option<usize>) -> Self {
        Self {
            name,
            depth,
            is_captured : false
        }
    }
}

impl Compiler {
    pub fn new(source : &str, func_type: FunctionType) -> Self {
        let mut locals : Vec<Local> = Vec::with_capacity(u8::MAX as usize + 1);

        let tokens = Box::into_raw(Box::new(init_scanner(source).into_iter().peekable()));

        match func_type {
            FunctionType::Function => {
                locals.push(Local::new("".into(), Some(0)));
            }
            _ => {
                locals.push(Local::new("this".into(), Some(0)));
            }
        }

        Self {
            tokens,
            chunk : Box::into_raw(Box::new(Chunk::new())),
            function : None,
            function_type : func_type,
            locals,
            scope_depth : 0,
            enclosing : null_mut(),
            func_up_count : 0,
            up_vals : [UpVal::default(); MAX_UPS as usize],
            class_compiler : null_mut(),
            break_points : Vec::new()
        }
    }

    pub fn with_enclosing_and_tokens(tokens : *mut Peekable<std::vec::IntoIter<Token>>, enclosing : *mut Compiler, name : Ustr, func_type : FunctionType) -> Self {
        let mut locals : Vec<Local> = Vec::with_capacity(u8::MAX as usize + 1);

        match func_type {
            FunctionType::Function => {
                locals.push(Local::new("".into(), Some(0)));
            }
            _ => {
                locals.push(Local::new("this".into(), Some(0)));
            }
        }

        Self {
            tokens,
            chunk : Box::into_raw(Box::new(Chunk::new())),
            function : None,
            function_type : func_type,
            locals,
            scope_depth : 0,
            enclosing,
            func_up_count : 0,
            up_vals : [UpVal::default(); MAX_UPS as usize],
            class_compiler : null_mut(),
            break_points : Vec::new()
        }
    }

    pub fn print(&self) {
        println!("Tokens: {:?}", self.tokens);
    }

    pub fn get_token_count(&self) -> usize {
        unsafe {
            (*self.tokens).len()
        }

    }

    pub fn compile(&mut self) -> Option<Rc<ObjFunction>> {
        loop {
            unsafe {
                if let None = (*self.tokens).peek() {
                    break;
                }
            }

            declaration(self, self.chunk);
        }

        if HAS_ERROR.load(Relaxed) {
            return None
        }

        self.end_compiler(0, "".into()).0
    }

    /// Generate Function from current chunk.
    fn end_compiler(&mut self, arity : u8, name : Ustr) -> (Option<Rc<ObjFunction>>, Option<[UpVal; 10]>) {
        emit_return(self.chunk, self.function_type);
        unsafe {
            // disassemble_chunk(&*chunk, "DEBUG CHUNK");

            if self.chunk.is_null() {
                eprintln!("Chunk is null");
                return (None, None)
            }

            // eat chunk object and set pointer to null, also set enclosing to null
            let chunk = Box::from_raw(self.chunk);
            self.chunk = ptr::null_mut();
            self.enclosing = null_mut();
            self.class_compiler = null_mut();

            // Create ObjFunction with chunk
            let mut obj_func = ObjFunction::with_chunk(arity, name, *chunk);
            obj_func.set_up_values(self.func_up_count);
            self.function = Some(Rc::new(obj_func));
            (self.function.clone(), Some(self.up_vals))
        }
    }
}

fn expression(compiler : &mut Compiler, chunk : *mut Chunk) {
    parse_precedence(compiler, chunk, Precedence::Assignment);
}

fn declaration(compiler : &mut Compiler, chunk : *mut Chunk) {
    unsafe {
        if let Some(class_token) = eat_token(&mut *compiler.tokens, TokenType::Class) {
            class_declaration(compiler, chunk, &class_token);
        } else if let Some(func_token) = eat_token(&mut *compiler.tokens, TokenType::Func) {
            func_declaration(compiler, chunk, &func_token);
        } else if let Some(var_token) = eat_token(&mut *compiler.tokens, TokenType::Var) {
            var_declaration(compiler, chunk, &var_token);
        } else {
            statement(compiler, chunk);
        }

        if HAS_ERROR.load(Relaxed) {
            synchronize(&mut *compiler.tokens);
        }
    }

}

fn var_declaration(compiler : &mut Compiler, chunk : *mut Chunk, var_token : &Token) {
    let line_number = var_token.get_line();

    let (Some(index), _) = parse_variable(compiler, chunk, var_token) else {
        error_at(var_token, "expect variable name");
        return
    };

    unsafe {
        if let Some(_equal_token) = eat_token(&mut *compiler.tokens, TokenType::Equal) {
            expression(compiler, chunk);
        } else {
            emit_byte(chunk, Instruction::Nil as u8, line_number);
        }

        let Some(_semicolon) = eat_token(&mut *compiler.tokens, TokenType::Semicolon) else {
            error_at(var_token, "expect ';' after variable declaration");
            return
        };
    }

    define_variable(compiler, chunk, index, line_number);
}

/// Parse identifier and return its index in constants table.
fn parse_variable(compiler : &mut Compiler, chunk : *mut Chunk, _var_token : &Token) -> (Option<u8>, Ustr) {
    unsafe {
        let Some(global) = (*compiler.tokens).next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
            return (None, ustr(""))
        };

        declare_variable(compiler, &global);
        if compiler.scope_depth > 0 {
            return (Some(0), global.get_lexeme())
        }

        let index = make_constant(chunk, Value::Identifier(global.get_lexeme()));

        (Some(index), global.get_lexeme())
    }
}

fn declare_variable(compiler : &mut Compiler, name : &Token) {
    if compiler.scope_depth == 0 {
        return
    }

    add_local(compiler, name);
}

fn add_local(compiler : &mut Compiler, name : &Token) {
    if compiler.locals.len() == u8::MAX as usize {
        error_at(name, "Too many local variables in function");
    }

    for local in compiler.locals.iter().rev() {
        if let Some(local_depth) = local.depth && local_depth < compiler.scope_depth {
            break
        }

        if name.get_lexeme() == local.name {
            error_at(name, "Already a variable with this name in this scope");
        }
    }

    let local = Local::new(name.get_lexeme(), None);
    compiler.locals.push(local);
}

fn define_variable(compiler : &mut Compiler, chunk : *mut Chunk, global : u8, line : usize) {
    if compiler.scope_depth > 0 {
        // mark as initialized
        compiler.locals.last_mut().unwrap().depth = Some(compiler.scope_depth);
        return
    }

    emit_bytes(chunk, Instruction::DefGlobal as u8, global, line);
}

fn arg_list(compiler : &mut Compiler, chunk : *mut Chunk, left_paren : &Token) -> u8 {
    let mut count = 0;
    loop {
        unsafe {
            let peek = (*compiler.tokens).peek();

            if let Some(token) = peek {
                if let TokenType::RightParen = token.get_type() {
                    break
                }
            }

            expression(compiler, chunk);
            if count == u8::MAX {
                error_at(left_paren, "Can't have more than 255 arguments");
            }
            count += 1;

            let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Comma) else {
                break
            };
        }
    }

    unsafe {
        if let Some(_) = eat_token(&mut *compiler.tokens, TokenType::RightParen)  {

        } else {
            error_at(left_paren, "Expect ')' after arguments");
        }
    }

    count
}

fn and(compiler : &mut Compiler, chunk : *mut Chunk, operator : &Token, _can_assign : bool) {
    let line_number = operator.get_line();

    let end_jump = emit_jump(chunk, Instruction::JumpFalse as u8, line_number);

    emit_byte(chunk, Instruction::Pop as u8, line_number);

    parse_precedence(compiler, chunk, Precedence::And);

    patch_jump(chunk, end_jump);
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

fn statement(compiler : &mut Compiler, chunk : *mut Chunk) {
    unsafe {
        if let Some(redact_token) = (*compiler.tokens).next_if(|tok| if let TokenType::Redact = tok.get_type() {true} else {false}) {
            redact_statement(compiler, chunk, &redact_token);
        } else if let Some(for_token) = eat_token(&mut *compiler.tokens, TokenType::For) {
            for_statement(compiler, chunk, &for_token);
        } else if let Some(on_token) = (*compiler.tokens).next_if(|tok| if let TokenType::On = tok.get_type() {true} else {false}) {
            on_statement(compiler, chunk, &on_token);
        } else if let Some(return_token) = (*compiler.tokens).next_if(|tok| if let TokenType::Return = tok.get_type() {true} else {false}) {
            if let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Semicolon) {
                emit_return(chunk, compiler.function_type);
            } else {
                if let FunctionType::Initializer = compiler.function_type {
                    error_at(&return_token, "Can't return a value from an init");
                    return
                }

                expression(compiler, chunk);

                let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Semicolon) else {
                    error_at(&return_token, "Expect ';' after return value");
                    return
                };

                emit_byte(chunk, Instruction::Ret as u8, return_token.get_line());
            }
        }
        else if let Some(while_token) = (*compiler.tokens).next_if(|tok| if let TokenType::While = tok.get_type() {true} else {false}) {
            while_statement(compiler, chunk, &while_token);
        } else if let Some(left_brace) = (*compiler.tokens).next_if(|tok| if let TokenType::LeftBrace = tok.get_type() {true} else {false}) {
            begin_scope(compiler);
            block(compiler, chunk, &left_brace);
            end_scope(compiler, chunk, &left_brace);
        } else if let Some(break_token) = (*compiler.tokens).next_if(|tok| if let TokenType::Break = tok.get_type() {true} else {false}) {
            break_statement(compiler, chunk, &break_token);
        } else {
            expression_statement(compiler, chunk);
        }
    }
}

fn break_statement(compiler : &mut Compiler, chunk : *mut Chunk, break_token : &Token) {
    let offset = emit_jump(chunk, Instruction::Jump as u8, break_token.get_line());
    compiler.break_points.push(offset);

    unsafe {
        let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Semicolon) else {
            error_at(break_token, "Expect ';' after 'break'");
            return
        };
    }

}

fn for_statement(compiler : &mut Compiler, chunk : *mut Chunk, for_token : &Token) {
    begin_scope(compiler);

    unsafe {
        let Some(_) = eat_token(&mut *compiler.tokens, TokenType::LeftParen) else {
            error_at(for_token, "Expect '(' after 'for'.");
            return
        };

        // Optional Initializer
        if let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Semicolon) {

        } else if let Some(var_token) = eat_token(&mut *compiler.tokens, TokenType::Var) {
            var_declaration(compiler, chunk, &var_token);
        } else {
            expression_statement(compiler, chunk);
        }

        let mut loop_start = {
            (*chunk).get_code().len()
        };

        let line_number = for_token.get_line();

        // look for semicolon or condition clause
        let exit_jump = {
            match eat_token(&mut *compiler.tokens, TokenType::Semicolon) {
                Some(_) => None, // if semicolon is present, then there is no condition clause
                None => {
                    // if semicolon was not present, call expression to get condition clause,
                    // search for semicolon and then return the exit_jump offset
                    expression(compiler, chunk);
                    let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Semicolon) else {
                        error_at(for_token, "Expect ';' after loop condition.");
                        return
                    };

                    let exit_jump = emit_jump(chunk, Instruction::JumpFalse as u8, line_number);
                    emit_byte(chunk, Instruction::Pop as u8, line_number);
                    Some(exit_jump)
                }
            }
        };

        if let Some(_) = eat_token(&mut *compiler.tokens, TokenType::RightParen) {

        } else {
            // Skip increment and jump to body
            let body_jump = emit_jump(chunk, Instruction::Jump as u8, line_number);

            // compile increment expression and then remove it from stack since it's not needed
            let increment_start = {
                (*chunk).get_code().len()
            };
            expression(compiler, chunk);
            emit_byte(chunk, Instruction::Pop as u8, line_number);

            let Some(_) = eat_token(&mut *compiler.tokens, TokenType::RightParen) else {
                error_at(for_token, "Expect ')' after for clauses.");
                return
            };

            // set a loop to get back to the conditional
            emit_loop(chunk, loop_start, line_number);
            loop_start = increment_start;
            patch_jump(chunk, body_jump); // patch body_jump to skip the increment and get to the body
        }

        // body
        statement(compiler, chunk);
        emit_loop(chunk, loop_start, line_number);
        if let Some(exit) = exit_jump {
            patch_jump(chunk, exit);
            emit_byte(chunk, Instruction::Pop as u8, line_number);
        }

        if compiler.break_points.len() > 0 {
            patch_jump(chunk, compiler.break_points.pop().unwrap());
        }
        end_scope(compiler, chunk, for_token);
    }


}

fn expression_statement(compiler : &mut Compiler, chunk : *mut Chunk) {
    expression(compiler, chunk);

    unsafe {
        if let Some(semicolon) = (*compiler.tokens).next_if(|tok| if let TokenType::Semicolon = tok.get_type() {true} else {false}) {
            emit_byte(chunk, Instruction::Pop as u8, semicolon.get_line());
        } else if let Some(token) = (*compiler.tokens).peek() {
            error_at(token, "Expected semicolon after expression statement");
        }
    }
}

fn on_statement(compiler : &mut Compiler, chunk : *mut Chunk, on_token : &Token) {
    unsafe {
        let Some(_) = (*compiler.tokens).next_if(|tok| if let TokenType::LeftParen = tok.get_type() {true} else {false}) else {
            error_at(on_token, "Expect '(' after 'on'.");
            return
        };

        let line_number = on_token.get_line();

        expression(compiler, chunk);

        let Some(_) = (*compiler.tokens).next_if(|tok| if let TokenType::RightParen = tok.get_type() {true} else {false}) else {
            error_at(on_token, "Expect ')' after condition.");
            return
        };

        // tells the vm where to jump when executing the otherwise branch
        let then_jump = emit_jump(chunk, Instruction::JumpFalse as u8, line_number);

        // Pop expression value from stack
        emit_byte(chunk, Instruction::Pop as u8, line_number);

        // compile then branch
        statement(compiler, chunk);

        let else_jump = emit_jump(chunk, Instruction::Jump as u8, line_number);

        patch_jump(chunk, then_jump);

        // Pop expression value from stack
        emit_byte(chunk, Instruction::Pop as u8, line_number);

        if let Some(_) = (*compiler.tokens).next_if(|tok| if let TokenType::Otherwise = tok.get_type() {true} else {false}) {
            statement(compiler, chunk);
        }

        // tells the VM where to jump after the then branch
        patch_jump(chunk, else_jump);
    }
}

fn block(compiler : &mut Compiler, chunk : *mut Chunk, left_brace : &Token) {
    unsafe {
        while let Some(token) = (*compiler.tokens).peek() {
            if let TokenType::RightBrace = token.get_type() {
                break
            }

            declaration(compiler, chunk);
        }

        let Some(_right_brace) = (*compiler.tokens).next_if(|tok| if let TokenType::RightBrace = tok.get_type() {true} else {false}) else {
            error_at(left_brace, "expected '}' after block");
            return
        };
    }
}

fn function(compiler : &mut Compiler, chunk : *mut Chunk, func_token : &Token, name : Ustr, func_type : FunctionType) {
    unsafe {
        let mut new_compiler = Compiler::with_enclosing_and_tokens(compiler.tokens, compiler as *mut Compiler, name, func_type);
        new_compiler.class_compiler = compiler.class_compiler;

        let new_chunk = new_compiler.chunk;
        begin_scope(&mut new_compiler);

        let Some(_left_paren) = eat_token(&mut *compiler.tokens, TokenType::LeftParen) else {
            error_at(func_token, "Expect '(' before function name");
            return
        };

        // Get function params
//         let mut arity : u8 = 0;
//
//         loop {
//             let (index, _) = parse_variable(&mut new_compiler, new_chunk, func_token);
//
//             if let None = index {
//                 break
//             }
//
//             arity += 1;
//
//             if arity > u8::MAX {
//                 error_at(func_token, "Can't have more than 255 parameters");
//                 return
//             }
//
//             let constant = index.unwrap();
//             define_variable(&mut new_compiler, new_chunk, constant, func_token.get_line());
//
//             let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Comma) else {
//                 break
//             };
//         }
//
        let arity = argument_list(&mut new_compiler, new_chunk, func_token);

        let Some(_right_paren) = eat_token(&mut *compiler.tokens, TokenType::RightParen) else {
            error_at(func_token, "Expect ')' after params");
            return
        };

        let Some(left_brace) = eat_token(&mut *compiler.tokens, TokenType::LeftBrace) else {
            error_at(func_token, "Expect '{' before function body");
            return
        };

        block(&mut new_compiler, new_chunk, &left_brace);
        end_scope(&mut new_compiler, new_chunk, func_token);

        let (func_or_none, ups_or_none) = new_compiler.end_compiler(arity, name);
        let fun = func_or_none.unwrap();
        let line = func_token.get_line();

        let closure = Rc::new(fun.to_closure());
        emit_bytes(chunk, Instruction::Closure as u8, make_constant(chunk, Value::Closure(Rc::clone(&closure))), line);

        let ups = ups_or_none.unwrap();
        for i in 0..closure.get_up() as usize {
            let byte = {
                if ups[i].is_local == true {
                    1
                } else {
                    0
                }
            };

            emit_byte(chunk, byte, line);
            emit_byte(chunk, compiler.up_vals[i].index, line);
        }
    }
}

fn argument_list(mut compiler : &mut Compiler, chunk : *mut Chunk, func_token : &Token) -> u8 {
    // Get function params
    let mut arity : u8 = 0;

    loop {
        let (index, _) = parse_variable(&mut compiler, chunk, func_token);

        if let None = index {
            break
        }

        arity += 1;

        if arity > u8::MAX {
            error_at(func_token, "Can't have more than 255 parameters");
            return 0
        }

        let constant = index.unwrap();
        define_variable(&mut compiler, chunk, constant, func_token.get_line());

        unsafe {
            let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Comma) else {
                break
            };
        }
    }

    arity
}

fn class_declaration(compiler : &mut Compiler, chunk : *mut Chunk, class_token : &Token) {
    unsafe {
        let Some(id) = (*compiler.tokens).next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
            error_at(class_token, "Expected identifier after class");
            return
        };

        let idx = make_constant(chunk, Value::Identifier(id.get_lexeme()));
        let line = class_token.get_line();

        declare_variable(compiler, &id);
        emit_bytes(chunk, Instruction::Class as u8, idx, line);
        define_variable(compiler, chunk, idx, line);

        let class_comp = Box::into_raw(Box::new(ClassCompiler {
            enclosing : compiler.class_compiler,
            has_super : false
        }));

        compiler.class_compiler = class_comp;

        // check for inheritance
        if let Some(less) = (*compiler.tokens).next_if(|tok| if let TokenType::Less = tok.get_type() {true} else {false}) {
            let Some(superclass) =  (*compiler.tokens).next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
                error_at(&less, "Expect superclass name");
                return
            };

            // load superclass
            variable(compiler, chunk, &superclass, false);
            if id.get_lexeme() == superclass.get_lexeme() {
                error_at(&id, "Class cannot inherit from itself");
                return
            }

            begin_scope(compiler);
            add_local(compiler, &Token::synthetic(TokenType::Super, &ustr("super")));
            define_variable(compiler, chunk, 0, line);

            // load subclass
            named_variable(compiler, chunk, &id, false);
            emit_byte(chunk, Instruction::Inherit as u8, line);
            (*class_comp).has_super = true;
        }

        named_variable(compiler, chunk, &id, false);

        let Some(_) = (*compiler.tokens).next_if(|tok| if let TokenType::LeftBrace = tok.get_type() {true} else {false}) else {
            error_at(class_token, "Expected identifier after class");
            return
        };

        loop {
            if let Some(right_brace) = (*compiler.tokens).peek() && let TokenType::RightBrace = right_brace.get_type() {
                break
            }

            let Some(func_token) = (*compiler.tokens).next_if(|tok| if let TokenType::Func = tok.get_type() {true} else {false}) else {
                error_at(class_token, "Expected identifier after class");
                return
            };

            method(compiler, chunk, &func_token);
        }

        let Some(_) = (*compiler.tokens).next_if(|tok| if let TokenType::RightBrace = tok.get_type() {true} else {false}) else {
            error_at(class_token, "Expected identifier after class");
            return
        };

        emit_byte(chunk, Instruction::Pop as u8, class_token.get_line());

        if (*class_comp).has_super {
            end_scope(compiler, chunk, class_token);
        }

        compiler.class_compiler = (*class_comp).enclosing;
        (*class_comp).enclosing = null_mut();

        drop(Box::from_raw(class_comp));
    }
}

fn func_declaration(compiler : &mut Compiler, chunk : *mut Chunk, func_token : &Token) {
    let (Some(id), name) = parse_variable(compiler, chunk, func_token) else {
        error_at(func_token, "Expect function name");
        return
    };

    // No need to mark initialized if the function is global
    if compiler.scope_depth > 0 {
        compiler.locals.last_mut().unwrap().depth = Some(compiler.scope_depth);
    }

    function(compiler, chunk, func_token, name, FunctionType::Function);

    define_variable(compiler, chunk, id, func_token.get_line());
}

fn method(compiler : &mut Compiler, chunk : *mut Chunk, func_token : &Token) {
    unsafe {
        let Some(id) = (*compiler.tokens).next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
            error_at(func_token, "Expected identifier after func declaration");
            return
        };

        let constant = make_constant(chunk, Value::Identifier(id.get_lexeme()));

        if id.get_lexeme() == "init" {
            function(compiler, chunk, func_token, id.get_lexeme(), FunctionType::Initializer);
        } else {
            function(compiler, chunk, func_token, id.get_lexeme(), FunctionType::Method);
        }

        emit_bytes(chunk, Instruction::Method as u8, constant, func_token.get_line());
    }
}

fn begin_scope(compiler : &mut Compiler) {
    compiler.scope_depth += 1;
}

fn end_scope(compiler : &mut Compiler, chunk : *mut Chunk, block_token : &Token) {
    compiler.scope_depth -= 1;
    let line = block_token.get_line();

    // remove all locals in the popped scope and emit Pop instruction
    compiler.locals.retain(|local| if let Some(local_depth) = local.depth && local_depth  <= compiler.scope_depth {true} else {
        emit_byte(chunk, Instruction::Pop as u8, line);
        false
    });
}

fn redact_statement(compiler : &mut Compiler, chunk : *mut Chunk, redact_token : &Token) {
    expression(compiler, chunk);

    unsafe {
        let Some(_semicolon) = (*compiler.tokens).next_if(|tok| if let TokenType::Semicolon = tok.get_type() {true} else {false}) else {
            error_at(redact_token, "expected ';' after value");
            return
        };
    }

    emit_byte(chunk, Instruction::Redact as u8, redact_token.get_line());
}

fn while_statement(compiler : &mut Compiler, chunk : *mut Chunk, while_token : &Token) {
    let loop_start = unsafe {
        (*chunk).get_code().len()
    };

    unsafe {
        let Some(_) = eat_token(&mut *compiler.tokens, TokenType::LeftParen) else {
            error_at(while_token, "Expect '(' after 'while'.");
            return
        };

        // condition
        expression(compiler, chunk);

        let Some(_) = eat_token(&mut *compiler.tokens, TokenType::RightParen) else {
            error_at(while_token, "Expect ')' after condition.");
            return
        };

        let line_number = while_token.get_line();
        let exit_jump = emit_jump(chunk, Instruction::JumpFalse as u8, line_number);

        emit_byte(chunk, Instruction::Pop as u8, line_number); // remove value of expression
        statement(compiler, chunk);

        emit_loop(chunk, loop_start, line_number);
        patch_jump(chunk, exit_jump);
        emit_byte(chunk, Instruction::Pop as u8, line_number);
    }

    if compiler.break_points.len() > 0 {
        patch_jump(chunk, compiler.break_points.pop().unwrap());
    }
}

fn eat_token(tokens : &mut Peekable<IntoIter<Token>>, t : TokenType) -> Option<Token> {
    tokens.next_if(|tok| if discriminant(&t) == discriminant(tok.get_type()) {true} else {false})
}

fn unary(compiler : &mut Compiler, chunk : *mut Chunk, operator : &Token, _can_assign : bool) {
    parse_precedence(compiler, chunk, Precedence::Unary);

    let line_number = operator.get_line();
    match operator.get_type() {
        TokenType::Minus => emit_byte(chunk, Instruction::Negate as u8, line_number),
        TokenType::Bang => emit_byte(chunk, Instruction::Not as u8, line_number),
        _ => todo!()
    }
}

fn grouping(compiler : &mut Compiler, chunk : *mut Chunk, token : &Token, _can_assign : bool) {
    expression(compiler, chunk);

    unsafe {
        if let None = (*compiler.tokens).next_if(|token| if let TokenType::RightParen = token.get_type() {true} else {false}) {
            error_at(&token, "Expected closing ')'");
        }
    }
}

fn binary(compiler : &mut Compiler, chunk : *mut Chunk, operator : &Token, _can_assign : bool) {
    let precedence = get_rule(operator.get_type()).2;

    let precedence = Precedence::try_from(precedence as u8 + 1u8).unwrap();

    // Consumes the next token after the operator
    parse_precedence(compiler, chunk, precedence);

    let line_number = operator.get_line();
    match operator.get_type() {
        TokenType::Plus => emit_byte(chunk, Instruction::Add as u8, line_number),
        TokenType::Minus => emit_byte(chunk, Instruction::Sub as u8, line_number),
        TokenType::Star => emit_byte(chunk, Instruction::Mult as u8, line_number),
        TokenType::Slash => emit_byte(chunk, Instruction::Divide as u8, line_number),
        TokenType::BangEqual => emit_bytes(chunk, Instruction::Equal as u8, Instruction::Not as u8, line_number),
        TokenType::EqualEqual => emit_byte(chunk, Instruction::Equal as u8, line_number),
        TokenType::Greater => emit_byte(chunk, Instruction::Greater as u8, line_number),
        TokenType::GreaterEqual => emit_bytes(chunk, Instruction::Less as u8, Instruction::Not as u8, line_number),
        TokenType::Less => emit_byte(chunk, Instruction::Less as u8, line_number),
        TokenType::LessEqual => emit_bytes(chunk, Instruction::Greater as u8, Instruction::Not as u8, line_number),
        _ => return
    }
}

fn call(compiler : &mut Compiler, chunk : *mut Chunk, operator : &Token, _can_assign : bool) {
    let arg_count = arg_list(compiler, chunk, operator);
    emit_bytes(chunk, Instruction::Call as u8, arg_count, operator.get_line());
}

fn dot(compiler : &mut Compiler, chunk : *mut Chunk, operator : &Token, can_assign : bool) {
    unsafe {
        let Some(id) = (*compiler.tokens).next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
            error_at(operator, "Expect property name after '.'");
            return
        };

        let name = make_constant(chunk, Value::Identifier(id.get_lexeme()));

        let line = operator.get_line();

        // check for equal sign
        if let TokenType::Equal = (*compiler.tokens).peek().unwrap().get_type() && can_assign {
            (*compiler.tokens).next();
            expression(compiler, chunk);
            emit_bytes(chunk, Instruction::SetProperty as u8, name, line);
        }
        else if let TokenType::LeftParen = (*compiler.tokens).peek().unwrap().get_type() {
            (*compiler.tokens).next();
            let arg_count = argument_list(compiler, chunk, operator);
            let TokenType::RightParen = eat_token(&mut *compiler.tokens, TokenType::RightParen).unwrap().get_type() else {
                error_at(operator, "Expected ')' after argument list");
                return
            };
            emit_bytes(chunk, Instruction::Invoke as u8, name, line);
            emit_byte(chunk, arg_count, line);
        }
        else {
            emit_bytes(chunk, Instruction::GetProperty as u8, name, line);
        }
    }


}

fn literal(_compiler : &mut Compiler, chunk : *mut Chunk, token : &Token, _can_assign : bool) {
    let line_number = token.get_line();

    match token.get_type() {
        TokenType::ThoughtCrime => emit_byte(chunk, Instruction::Tc as u8, line_number),
        TokenType::Nil => emit_byte(chunk, Instruction::Nil as u8, line_number),
        TokenType::Truth => emit_byte(chunk, Instruction::Truth as u8, line_number),
        _ => return
    }
}

/// Used to call function pointers for prefix and infix functions.
fn parse_precedence(compiler : &mut Compiler, chunk : *mut Chunk, precedence : Precedence) {
    // most likely begins by popping from tokens and receiving an element such as '(' or 'number'
    unsafe {
        let Some(mut item) = (*compiler.tokens).next() else {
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

        prefix_func(compiler, chunk, &mut item, can_assign);

        while let Some(item) = (*compiler.tokens).peek() {
            if precedence as u8 <= (get_rule(item.get_type()).2 as u8) {
                let mut token = (*compiler.tokens).next().unwrap();

                if let Some(infix_func) = get_rule(token.get_type()).1 {
                    infix_func(compiler, chunk, &mut token, can_assign);

                    if let TokenType::Equal = token.get_type() && can_assign {
                        error_at(&token, "Invalid assignment target");
                    }
                }
            } else {
                break
            }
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

fn string(_compiler : &mut Compiler, chunk : *mut Chunk, token : &Token, _can_assign : bool) {
    if let TokenType::String(s) = token.get_type() {
        emit_constant(chunk, Value::String(s.clone()), token.get_line());
    }
}

fn variable(compiler : &mut Compiler, chunk : *mut Chunk, token : &Token, can_assign : bool) {
    named_variable(compiler, chunk, token, can_assign)
}

fn this(compiler : &mut Compiler, chunk : *mut Chunk, this_token : &Token, _can_assign : bool) {
    if compiler.class_compiler.is_null() {
        error_at(this_token, "Can't use 'this' outside of a class");
        return
    }

    variable(compiler, chunk, this_token, false);
}

fn named_variable(compiler : &mut Compiler, chunk : *mut Chunk, name : &Token, can_assign : bool) {
    let (get_instr, set_instr, index) =  {
        match resolve_local(compiler, name) {
            Some(index) => (Instruction::GetLocal, Instruction::SetLocal, index),
            None => {
                if let Some(i) = resolve_up(compiler, name) {
                    (Instruction::GetUp, Instruction::SetUp, i)
                } else {
                    (Instruction::GetGlobal, Instruction::SetGlobal, make_constant(chunk, Value::Identifier(name.get_lexeme())))
                }
            }
        }
    };

    let line_number = name.get_line();

    unsafe {
        if let Some(_equal_token) = (*compiler.tokens).next_if(|tok| if let TokenType::Equal = tok.get_type() {true} else {false}) && can_assign {
            expression(compiler, chunk);
            emit_bytes(chunk, set_instr as u8, index, line_number);
        } else {
            emit_bytes(chunk, get_instr as u8, index, line_number);
        }
    }
}

/// Returns index of local value. Follows stack semantics.
fn resolve_local(compiler : &mut Compiler, name : &Token) -> Option<u8> {
    for (index, local) in compiler.locals.iter().enumerate().rev() {
        if name.get_lexeme() == local.name {
            if let None = local.depth {
                error_at(name, "Can't read local variable in its own initializer");
                return None
            }

            return Some(index as u8)
        }
    }

    None
}

fn add_up(compiler : &mut Compiler, index : u8, is_local : bool) -> u8 {
    // println!("Attempting to add up with index {}", index);

    let up_count = compiler.func_up_count as usize;

    for i in 0..up_count {
        let val = compiler.up_vals[i];

        if val.index == index && val.is_local == is_local {
            return i as u8
        }
    }

    if up_count as u8 == MAX_UPS {
        eprintln!("Too many closure variables in function");
        return 0;
    }

    compiler.up_vals[up_count].is_local = is_local;
    compiler.up_vals[up_count].index = index;

    compiler.func_up_count += 1;
    up_count as u8
}

fn resolve_up(compiler : &mut Compiler, name : &Token) -> Option<u8> {
    if compiler.enclosing.is_null() {
        return None
    }

    unsafe {
        let local_or_none = resolve_local(&mut *compiler.enclosing, name);

        if let None = local_or_none {
            let up_or_none = resolve_up(&mut *compiler.enclosing, name);

            let Some(up) = up_or_none else {
                return None;
            };

            return Some(add_up(compiler, up, false));
        }

        let local = local_or_none.unwrap();
        // println!("Else local");
        (&mut *compiler.enclosing).locals.get_mut(local as usize).unwrap().is_captured = true;
        Some(add_up(compiler, local, true))
    }
}

fn super_(compiler : &mut Compiler, chunk : *mut Chunk, super_token : &Token, _can_assign : bool) {
    unsafe {
        if compiler.class_compiler.is_null() {
            error_at(super_token, "Can't user 'super' outside of a class");
            return;
        } else if !(*compiler.class_compiler).has_super {
            error_at(super_token, "Can't user 'super' in a class with no superclass");
            return;
        }

        let Some(_) = eat_token(&mut *compiler.tokens, TokenType::Dot) else {
            error_at(super_token, "Expect '.' after 'super'");
            return;
        };

        let Some(method) = (*compiler.tokens).next_if(|tok| if let TokenType::Identifier(_) = tok.get_type() {true} else {false}) else {
            error_at(super_token, "Expect superclass method name");
            return;
        };

        let name = make_constant(chunk, Value::Identifier(method.get_lexeme()));

        named_variable(compiler, chunk, &Token::synthetic(TokenType::This, &ustr("this")), false);
        named_variable(compiler, chunk, &Token::synthetic(TokenType::Super, &ustr("super")), false);
        emit_bytes(chunk, Instruction::GetSuper as u8, name, method.get_line());
    }

}

fn number(_compiler : &mut Compiler, chunk : *mut Chunk, token : &Token, _can_assign : bool) {
    if let TokenType::Number(n) = token.get_type() {
        emit_constant(chunk, Value::Number(n.clone()), token.get_line());
    }
}

fn or(compiler : &mut Compiler, chunk : *mut Chunk, token : &Token, _can_assign : bool) {
    let line_number = token.get_line();
    let else_jump = emit_jump(chunk, Instruction::JumpFalse as u8, line_number);
    let end_jump = emit_jump(chunk, Instruction::Jump as u8, line_number);

    patch_jump(chunk, else_jump);
    emit_byte(chunk, Instruction::Pop as u8, line_number);

    parse_precedence(compiler, chunk, Precedence::Or);
    patch_jump(chunk, end_jump);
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

fn emit_loop(chunk : *mut Chunk, loop_start : usize, line : usize) {
    emit_byte(chunk, Instruction::Loop as u8, line);

    unsafe {
        let offset = (*chunk).get_code().len() - loop_start + 2;

        if offset > u16::MAX as usize {
            eprintln!("Loop body too large")
        }

        emit_byte(chunk, ((offset as u16 >> 8) & 0xff) as u8, line);
        emit_byte(chunk, offset as u8 & 0xff, line);
    }
}

/// Emits jump instruction and two bytes for jump length. Requires back patching
fn emit_jump(chunk : *mut Chunk, instruction : u8,  line : usize) -> usize {
    emit_byte(chunk, instruction, line);
    emit_byte(chunk, 0xff, line);
    emit_byte(chunk, 0xff, line);

    unsafe {
        (*chunk).get_code().len() - 2
    }
}

fn emit_constant(chunk : *mut Chunk, value : Value, line : usize) {
    emit_bytes(chunk, Instruction::Constant as u8, make_constant(chunk, value), line);
}

fn emit_return(chunk : *mut Chunk, func_type : FunctionType) {
    // 999 Will serve as sentinel value
    if let FunctionType::Initializer = func_type {
        emit_bytes(chunk, Instruction::GetLocal as u8, 0, 999);
    } else {
        emit_byte(chunk, Instruction::Nil as u8, 999);
    }

    emit_byte(chunk, Instruction::Ret as u8, 999);
}

/// Patches in jump length into the given offset slots.
fn patch_jump(chunk : *mut Chunk, offset : usize) {
    unsafe {
        let jump : u32 = ((*chunk).get_code().len() - offset - 2) as u32;

        if jump > u16::MAX as u32 {
            eprintln!("Too much code to jump over");
        }

        (*chunk).get_code_mut()[offset] = (jump >> 8) as u8 & 0xff;
        (*chunk).get_code_mut()[offset + 1] = jump as u8 & 0xff;
    }
}

fn make_constant(chunk : *mut Chunk, value : Value) -> u8 {
    unsafe {
        if chunk.is_null() {
            eprintln!("Chunk is null");
        }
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

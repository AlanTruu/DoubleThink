use crate::chunks::{DEFAULT_CAPACITY};
use ustr::{Ustr, ustr};


#[repr(u8)]
#[derive(Debug, Clone)]
pub enum TokenType {

    // Single character tokens
    LeftParen = 0,
    RightParen = 1,
    LeftBrace = 2,
    RightBrace = 3,
    Comma = 4,
    Dot = 5,
    Minus = 6,
    Plus = 7,
    Semicolon = 8,
    Slash = 9,
    Star = 10,

    // Double character tokens
    Bang = 11,
    BangEqual = 12,
    Equal = 13,
    EqualEqual = 14,
    Greater = 15,
    GreaterEqual = 16,
    Less = 17,
    LessEqual = 18,

    // Literals
    Identifier(Ustr) = 19,
    String(Ustr) = 20,
    Number(f64) = 21,

    // keywords
    And = 22,
    Class = 23,
    Otherwise = 24, // Else
    ThoughtCrime = 25, // False
    For = 26,
    Func = 27,
    On = 28, // If
    Nil = 29,
    Or = 30,
    Redact = 31, // print
    Return = 32,
    Super = 33,
    This = 34,
    Truth = 35, // True
    Var = 36,
    While = 37,
    Error = 38,
    EoF = 39, // End of File
    Break = 40,
}

impl TokenType {
    pub fn get_index(&self) -> u8 {
        match self {
            TokenType::LeftParen => 0,
            TokenType::RightParen => 1,
            TokenType::LeftBrace => 2,
            TokenType::RightBrace => 3,
            TokenType::Comma => 4,
            TokenType::Dot => 5,
            TokenType::Minus => 6,
            TokenType::Plus => 7,
            TokenType::Semicolon => 8,
            TokenType::Slash => 9,
            TokenType::Star => 10,
            TokenType::Bang => 11,
            TokenType::BangEqual => 12,
            TokenType::Equal => 13,
            TokenType::EqualEqual => 14,
            TokenType::Greater => 15,
            TokenType::GreaterEqual => 16,
            TokenType::Less => 17,
            TokenType::LessEqual => 18,
            TokenType::Identifier(_) => 19,
            TokenType::String(_) => 20,
            TokenType::Number(_) => 21,
            TokenType::And => 22,
            TokenType::Class => 23,
            TokenType::Otherwise => 24,
            TokenType::ThoughtCrime => 25,
            TokenType::For => 26,
            TokenType::Func => 27,
            TokenType::On => 28,
            TokenType::Nil => 29,
            TokenType::Or => 30,
            TokenType::Redact => 31,
            TokenType::Return => 32,
            TokenType::Super => 33,
            TokenType::This => 34,
            TokenType::Truth => 35,
            TokenType::Var => 36,
            TokenType::While => 37,
            TokenType::Error => 38,
            TokenType::EoF => 39,
            TokenType::Break => 40
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    t : TokenType,
    lexeme : Ustr,
    line : usize
}

impl Token {
    pub fn new(t: TokenType, lexeme : Ustr, line : usize) -> Self {
        Self {
            t,
            lexeme,
            line
        }
    }

    pub fn get_lexeme(&self) -> Ustr {
        self.lexeme
    }

    pub fn get_type(&self) -> &TokenType {
        &self.t
    }

    pub fn get_line(&self) -> usize {
        self.line
    }

    pub fn synthetic(t : TokenType, lexeme : &Ustr) -> Self {
        Self {
            t,
            lexeme : *lexeme,
            line : 99
        }
    }
}

pub fn init_scanner(source : &str) -> Vec<Token> {
    let mut tokens : Vec<Token> = Vec::with_capacity(DEFAULT_CAPACITY);

    for (line_number, line) in source.lines().enumerate() {
        let mut chars = line.chars().peekable();

        loop {
            let Some(c) = chars.next() else {
                break;
            };

            let (t, lexeme) = match c {
                '(' => (TokenType::LeftParen, Ustr::from("(")),
                ')' =>( TokenType::RightParen, Ustr::from(")")),
                '{' => (TokenType::LeftBrace, Ustr::from("{")),
                '}' => (TokenType::RightBrace, Ustr::from("}")),
                ',' => (TokenType::Comma, Ustr::from(",")),
                '.' => (TokenType::Dot, Ustr::from(".")),
                '-' =>( TokenType::Minus, Ustr::from("-")),
                '+' => (TokenType::Plus, Ustr::from("+")),
                ';' => (TokenType::Semicolon, Ustr::from(";")),
                '*' => (TokenType::Star, Ustr::from("*")),
                '!' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                        chars.next(); //consume the equal sign
                        (TokenType::BangEqual, Ustr::from("!="))
                    } else {
                        (TokenType::Bang, Ustr::from("!"))
                    }
                },
                '=' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                        chars.next();
                        (TokenType::EqualEqual,  Ustr::from("=="))
                    } else {
                        (TokenType::Equal, Ustr::from("="))
                    }
                },
                '<' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                        chars.next();
                        (TokenType::LessEqual,  Ustr::from("<="))
                    } else {
                        (TokenType::Less,  Ustr::from("<"))
                    }
                },
                '>' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                     chars.next();
                     (TokenType::GreaterEqual,  Ustr::from(">="))
                    } else {
                        (TokenType::Greater,  Ustr::from(">"))
                    }
                },
                '/' => {
                    // if a comment is encountered, just skip the whole line
                    if let Some(ch) = chars.peek() && *ch == '/' {
                        break;
                    }

                    (TokenType::Slash, Ustr::from("/"))
                },
                ' ' | '\t' | '\r' => continue,
                '\n' => break,
                '"' => {
                    let mut str = String::new();
                    let mut closing = false;

                    while let Some(_) = chars.peek() {
                        let ch = chars.next().unwrap();
                        if ch == '"' {
                            closing = true;
                            break
                        }
                        str.push(ch);
                    }

                    // use closing flag to notify user that the string literal was never closed properly
                    // no multi-line strings in this interpreter, that would be a thoughtcrime
                    if !closing {
                        tokens.push(Token::new(TokenType::Error, ustr("Closing \" not found"), line_number + 1));
                        continue
                    }

                    let u_1 = Ustr::from(&str);
                    (TokenType::String(u_1), u_1)
                },
                'a'..='z' | 'A'..='Z' => {
                    let mut str = String::from(c);

                    while let Some(next) = chars.peek() && (next.is_ascii_alphanumeric() || next == &'_') {
                        let ch = chars.next().unwrap();
                        str.push(ch);
                    }

                    let u_1 = Ustr::from(&str);

                    let token_type = match u_1.as_str() {
                        "and" => TokenType::And,
                        "ministry" => TokenType::Class,
                        "otherwise" => TokenType::Otherwise,
                        "on" => TokenType::On,
                        "nil" => TokenType::Nil,
                        "or" => TokenType::Or,
                        "redact" => TokenType::Redact,
                        "return" => TokenType::Return,
                        "super" => TokenType::Super,
                        "var" => TokenType::Var,
                        "while" => TokenType::While,
                        "thoughtCrime" => TokenType::ThoughtCrime,
                        "truth" => TokenType::Truth,
                        "for" => TokenType::For,
                        "func" => TokenType::Func,
                        "this" => TokenType::This,
                        "break" => TokenType::Break,
                        _ => TokenType::Identifier(u_1)
                    };

                    (token_type, u_1)
                },
                '0'..='9' => {
                    let mut num = String::from(c);

                     while let Some(next) = chars.peek() && (next.is_numeric() || *next == '.') {
                        let digit = chars.next().unwrap();

                        num.push(digit);
                    }

                    let lexeme = Ustr::from(&num);

                    let float = num.parse::<f64>();

                    if let Ok(f) = float {
                        (TokenType::Number(f), lexeme)
                    } else {
                        tokens.push(Token::new(TokenType::Error, ustr("Not a valid number"), line_number+1));
                        continue
                    }
                },
                _ => (TokenType::Error, Ustr::from("Token error"))
            };

            if let TokenType::Error = t {
                tokens.push(Token::new(TokenType::Error, ustr("Unexpected character at line "), line_number + 1));
            }

            let token = Token::new(t, lexeme, line_number + 1);
            tokens.push(token);
        }
    }

    tokens
}

use crate::{chunks::DEFAULT_CAPACITY, scanner::TokenType::{LeftBrace, LeftParen, RightBrace, RightParen}};

#[repr(u8)]
#[derive(Debug)]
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
    Identifier(String) = 19,
    String(String) = 20,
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
        }
    }
}

#[derive(Debug)]
pub struct Token {
    t : TokenType,
    lexeme : String,
    line : usize
}

impl Token {
    pub fn new(t: TokenType, lexeme : String, line : usize) -> Self {
        Self {
            t,
            lexeme,
            line
        }
    }

    pub fn get_lexeme(&self) -> &str {
        &self.lexeme
    }

    pub fn get_type(&self) -> &TokenType {
        &self.t
    }

    pub fn get_line(&self) -> usize {
        self.line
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
                '(' => (TokenType::LeftParen, c.to_string()),
                ')' =>( TokenType::RightParen, c.to_string()),
                '{' => (TokenType::LeftBrace, c.to_string()),
                '}' => (TokenType::RightBrace, c.to_string()),
                ',' => (TokenType::Comma, c.to_string()),
                '.' => (TokenType::Dot, c.to_string()),
                '-' =>( TokenType::Minus, c.to_string()),
                '+' => (TokenType::Plus, c.to_string()),
                ';' => (TokenType::Semicolon, c.to_string()),
                '*' => (TokenType::Star, c.to_string()),
                '!' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                        chars.next(); //consume the equal sign
                        (TokenType::BangEqual, "!=".to_string())
                    } else {
                        (TokenType::Bang, "!".to_string())
                    }
                },
                '=' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                        chars.next();
                        (TokenType::EqualEqual, "==".to_string())
                    } else {
                        (TokenType::Equal, "=".to_string())
                    }
                },
                '<' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                        chars.next();
                        (TokenType::LessEqual, "<=".to_string())
                    } else {
                        (TokenType::Less, "<".to_string())
                    }
                },
                '>' => {
                    if let Some(ch) = chars.peek() && *ch == '='{
                     chars.next();
                     (TokenType::GreaterEqual, ">=".to_string())
                    } else {
                        (TokenType::Greater, ">".to_string())
                    }
                },
                '/' => {
                    // if a comment is encountered, just skip the whole line
                    if let Some(ch) = chars.peek() && *ch == '/' {
                        break;
                    }

                    (TokenType::Slash, "/".to_string())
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
                        tokens.push(Token::new(TokenType::Error, "Closing \" not found".to_string(), line_number + 1));
                        continue
                    }

                    let lexeme = str.clone();
                    (TokenType::String(str), lexeme)
                },
                'a'..='z' | 'A'..='Z' => {
                    let mut str = String::from(c);

                    while let Some(next) = chars.peek() && (next.is_ascii_alphanumeric() || next == &'_') {
                        let ch = chars.next().unwrap();
                        str.push(ch);
                    }
                    let lexeme = str.clone();

                    let token_type = match &lexeme as &str {
                        "and" => TokenType::And,
                        "class" => TokenType::Class,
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
                        _ => TokenType::Identifier(lexeme)
                    };

                    (token_type, str)
                },
                '0'..='9' => {
                    let mut num = String::from(c);

                     while let Some(next) = chars.peek() && (next.is_numeric() || *next == '.') {
                        let digit = chars.next().unwrap();

                        num.push(digit);
                    }

                    let lexeme = num.clone();

                    let float = num.parse::<f64>();

                    if let Ok(f) = float {
                        (TokenType::Number(f), lexeme)
                    } else {
                        tokens.push(Token::new(TokenType::Error, "Not a valid number".to_string(), line_number+1));
                        continue
                    }
                },
                _ => (TokenType::Error, c.to_string())
            };

            if let TokenType::Error = t {
                tokens.push(Token::new(TokenType::Error, "Unexpected character at line ".to_string(), line_number + 1));
            }

            let token = Token::new(t, lexeme, line_number + 1);
            tokens.push(token);
        }
    }

    tokens
}

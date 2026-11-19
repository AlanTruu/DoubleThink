pub enum TokenType {

    // Single character tokens
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // Double character tokens
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals
    Identifier(String),
    String(String),
    Number(f64),

    // keywords
    And,
    Class,
    Otherwise, // Else
    ThoughtCrime, // False
    Func,
    For,
    On, // If
    Nil,
    Or,
    Redact, // print
    Return,
    Super,
    This,
    Truth, // True
    Var,
    While,
    Break,

    //
    UnexpectedChar,

    EOF
}

pub struct Token {
    pub t : TokenType,
    pub lexeme : String,
    pub line : usize
}

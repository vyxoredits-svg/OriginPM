use crate::common::Span;

/// Enumerates the standard token categories of OriginPM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    // Keywords
    Let,
    Mut,
    Pub,
    Function,
    Type,
    Module,
    Import,
    If,
    Else,
    While,
    Break,
    Continue,
    Return,
    Match,
    Spawn,
    Async,
    Await,
    And,
    Or,
    Not,

    // Identifiers
    Identifier(String),

    // Literals
    IntLiteral(i64),
    FloatLiteral(String), // Preserved as string for exact precision mapping
    StringLiteral(String),
    CharLiteral(char),
    True,
    False,

    // Operator and Punctuation Symbols
    Colon,        // :
    Arrow,        // ->
    Assign,       // =
    Equal,        // ==
    NotEqual,     // !=
    Less,         // <
    LessEqual,    // <=
    Greater,      // >
    GreaterEqual, // >=
    Plus,         // +
    Minus,        // -
    Star,         // *
    Slash,        // /
    Percent,      // %
    Comma,        // ,
    Dot,          // .
    LParen,       // (
    RParen,       // )
    LBracket,     // [
    RBracket,     // ]

    // Layout Formatting Virtual Markers
    Indent,
    Outdent,
    Newline,
    
    // File Boundary
    Eof,
}

/// A structured lexical token pairing a TokenType and its source Span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub span: Span,
}

impl Token {
    pub fn new(token_type: TokenType, span: Span) -> Self {
        Self { token_type, span }
    }
}

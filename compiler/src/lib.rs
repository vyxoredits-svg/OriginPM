pub mod common;
pub mod diagnostics;
pub mod lexer;
pub mod ast;
pub mod parser;
pub mod semantic;
pub mod interpreter;
pub mod repl;
pub mod backend;

#[cfg(test)]
pub mod tests;

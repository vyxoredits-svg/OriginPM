use std::rc::Rc;
use std::cell::RefCell;
use std::fs;
use crate::interpreter::{Environment, Evaluator, Value};
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::diagnostics::DiagnosticsCollector;
use crate::repl::history::ReplHistory;

/// Execution results of parsed REPL console commands.
pub enum CommandResult {
    Handled,
    Exit,
    Reset,
    NotACommand,
}

/// Matches and executes interactive REPL commands beginning with ':'.
pub fn handle_repl_command(
    input: &str,
    env: &Rc<RefCell<Environment>>,
    _history: &ReplHistory,
) -> CommandResult {
    let trimmed = input.trim();
    if !trimmed.starts_with(':') {
        return CommandResult::NotACommand;
    }

    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    let command = parts[0];

    match command {
        ":exit" => CommandResult::Exit,
        ":reset" => {
            println!("Resetting REPL environment. All variables and custom types cleared.");
            CommandResult::Reset
        }
        ":help" => {
            print_repl_help();
            CommandResult::Handled
        }
        ":env" => {
            let bindings = env.borrow().list_bindings();
            if bindings.is_empty() {
                println!("Environment is empty.");
            } else {
                println!("Active Scope Variables:");
                for (name, val, is_mut) in bindings {
                    let mut_flag = if is_mut { "mut" } else { "const" };
                    println!("  {} {} = {:?}", mut_flag, name, val);
                }
            }
            CommandResult::Handled
        }
        ":ast" | ":tokens" => {
            println!("Use ':ast <expr>' or ':tokens <expr>' to inspect parsed listings directly.");
            CommandResult::Handled
        }
        _ if command.starts_with(":ast ") => {
            let code = &trimmed[5..];
            let mut collector = DiagnosticsCollector::new();
            let mut lexer = Lexer::new(code, "repl");
            let tokens = lexer.tokenize(&mut collector);
            
            if !collector.has_errors() {
                let mut parser = Parser::new(tokens, "repl", collector);
                if let Ok(ast) = parser.parse_statement() {
                    if let Ok(json_ast) = serde_json::to_string_pretty(&ast) {
                        println!("AST Representation:\n{}", json_ast);
                    }
                } else {
                    eprintln!("{}", parser.diagnostics.render_to_console(code));
                }
            } else {
                eprintln!("{}", collector.render_to_console(code));
            }
            CommandResult::Handled
        }
        _ if command.starts_with(":tokens ") => {
            let code = &trimmed[8..];
            let mut collector = DiagnosticsCollector::new();
            let mut lexer = Lexer::new(code, "repl");
            let tokens = lexer.tokenize(&mut collector);
            
            if !collector.has_errors() {
                println!("Token Stream:");
                for tok in tokens {
                    println!("  {:?} at {:?}", tok.token_type, tok.span.start);
                }
            } else {
                eprintln!("{}", collector.render_to_console(code));
            }
            CommandResult::Handled
        }
        _ if command.starts_with(":type ") => {
            let code = &trimmed[6..];
            let mut collector = DiagnosticsCollector::new();
            let mut lexer = Lexer::new(code, "repl");
            let tokens = lexer.tokenize(&mut collector);
            
            if !collector.has_errors() {
                let mut parser = Parser::new(tokens, "repl", collector);
                if let Ok(expr_ast) = parser.parse_expression() {
                    let mut eval = Evaluator::new(env.clone());
                    match eval.evaluate_expression(&expr_ast) {
                        Ok(val) => println!("Type: {}", val.type_name()),
                        Err(err) => eprintln!("{}", err.to_diagnostic("repl").message),
                    }
                }
            }
            CommandResult::Handled
        }
        _ if command.starts_with(":load ") => {
            let file_path = parts[1..].join(" ");
            match fs::read_to_string(&file_path) {
                Ok(source) => {
                    println!("Loading file '{}'...", file_path);
                    let mut collector = DiagnosticsCollector::new();
                    let mut lexer = Lexer::new(&source, &file_path);
                    let tokens = lexer.tokenize(&mut collector);

                    if !collector.has_errors() {
                        let mut parser = Parser::new(tokens, &file_path, collector);
                        match parser.parse_source_file() {
                            Ok(ast) => {
                                let mut eval = Evaluator::new(env.clone());
                                match eval.evaluate_source_file(&ast) {
                                    Ok(val) => {
                                        if val.type_name() != "None" {
                                            println!("Returned: {:?}", val);
                                        }
                                        println!("Success.");
                                    }
                                    Err(err) => eprintln!("{}", parser.diagnostics.render_to_console(&source) + &err.to_diagnostic(&file_path).message),
                                }
                            }
                            Err(_) => eprintln!("{}", parser.diagnostics.render_to_console(&source)),
                        }
                    } else {
                        eprintln!("{}", collector.render_to_console(&source));
                    }
                }
                Err(err) => eprintln!("Failed to load file '{}': {}", file_path, err),
            }
            CommandResult::Handled
        }
        _ => {
            println!("Unrecognized REPL command '{}'. Type :help for commands list.", command);
            CommandResult::Handled
        }
    }
}

fn print_repl_help() {
    println!("OriginPM Interactive REPL");
    println!("Session commands:");
    println!("  :help          Show this instruction guide");
    println!("  :exit          Terminate session and close shell");
    println!("  :reset         Wipe active variables environment");
    println!("  :env           Inspect variable bindings in active scope");
    println!("  :ast <expr>    Parse expression and print AST structure");
    println!("  :tokens <expr> Print token stream parsed from input");
    println!("  :type <expr>   Parse and print type name of expression");
    println!("  :load <file>   Load, parse and execute external module");
}

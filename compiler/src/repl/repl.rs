use std::io::{self, Write};
use std::rc::Rc;
use std::cell::RefCell;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::interpreter::{Environment, Evaluator, Value, register_builtins};
use crate::diagnostics::DiagnosticsCollector;
use crate::repl::history::ReplHistory;
use crate::repl::commands::{handle_repl_command, CommandResult};

/// Entry point to start the interactive REPL shell.
pub fn start_repl() {
    println!("OriginPM Interactive Shell (± 0.1.0)");
    println!("Type :help for session instructions, :exit to exit.");
    println!("Tip: End statements with ':' to start a multiline block (press Enter on empty line to finish).");

    let mut env = Rc::new(RefCell::new(Environment::new()));
    register_builtins(&mut env.borrow_mut());

    let mut history = ReplHistory::new();
    let stdin = io::stdin();

    loop {
        let mut buffer = String::new();
        let mut is_multiline = false;

        print!("opm> ");
        io::stdout().flush().unwrap();

        loop {
            let mut line = String::new();
            if stdin.read_line(&mut line).is_err() {
                break;
            }

            if line.trim().is_empty() && is_multiline {
                break;
            }

            buffer.push_str(&line);

            // If a line ends with a colon, it indicates a nesting block is opening
            if line.trim().ends_with(':') {
                is_multiline = true;
            }

            if !is_multiline {
                break;
            }

            print!(".... ");
            io::stdout().flush().unwrap();
        }

        let input = buffer.trim().to_string();
        if input.is_empty() {
            continue;
        }

        history.push(input.clone());

        // Process session commands
        match handle_repl_command(&input, &env, &history) {
            CommandResult::Exit => {
                println!("Closing OriginPM REPL shell.");
                break;
            }
            CommandResult::Reset => {
                env = Rc::new(RefCell::new(Environment::new()));
                register_builtins(&mut env.borrow_mut());
                continue;
            }
            CommandResult::Handled => continue,
            CommandResult::NotACommand => {}
        }

        // Execute code
        execute_repl_input(&input, &env);
    }
}

fn execute_repl_input(code: &str, env: &Rc<RefCell<Environment>>) {
    let mut collector = DiagnosticsCollector::new();

    // 1. Tokenize
    let mut lexer = Lexer::new(code, "repl");
    let tokens = lexer.tokenize(&mut collector);

    if collector.has_errors() {
        eprintln!("{}", collector.render_to_console(code));
        return;
    }

    // 2. Parse (supporting statement/expression evaluation DX)
    let mut parser = Parser::new(tokens, "repl", collector);
    let stmt_res = parser.parse_statement();

    if parser.diagnostics.has_errors() {
        eprintln!("{}", parser.diagnostics.render_to_console(code));
        return;
    }

    let stmt = match stmt_res {
        Ok(s) => s,
        Err(_) => return,
    };

    // 3. Tree-walk Evaluation
    let mut eval = Evaluator::new(env.clone());
    match eval.evaluate_statement(&stmt) {
        Ok((val, _)) => {
            // Print evaluated result value if it's an expression statement
            if let crate::ast::Statement::Expression(_) = stmt {
                if val.type_name() != "None" {
                    println!("=> {:?}", val);
                }
            }
        }
        Err(err) => {
            let diag = err.to_diagnostic("repl");
            let mut temp_collector = DiagnosticsCollector::new();
            temp_collector.emit(diag);
            eprintln!("{}", temp_collector.render_to_console(code));
        }
    }
}

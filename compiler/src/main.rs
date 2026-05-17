use std::env;
use std::fs;
use std::process;
use std::rc::Rc;
use std::cell::RefCell;

use originpm_compiler::lexer::Lexer;
use originpm_compiler::parser::Parser;
use originpm_compiler::semantic::SemanticAnalyzer;
use originpm_compiler::diagnostics::DiagnosticsCollector;
use originpm_compiler::interpreter::{Environment, Evaluator, register_builtins};
use originpm_compiler::backend::compile_to_native;
use originpm_compiler::repl::start_repl;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // If no arguments, launch interactive REPL shell
    if args.len() < 2 {
        start_repl();
        process::exit(0);
    }

    let file_path = &args[1];
    let use_json = args.iter().any(|arg| arg == "--format=json");

    // Check for native output targets flag
    let mut out_idx = None;
    for (i, arg) in args.iter().enumerate() {
        if arg == "-o" || arg == "--output" {
            out_idx = Some(i);
            break;
        }
    }

    let bin_out_path = if let Some(idx) = out_idx {
        if idx + 1 < args.len() {
            Some(args[idx + 1].clone())
        } else {
            None
        }
    } else {
        None
    };

    // 1. Read source file
    let source_code = match fs::read_to_string(file_path) {
        Ok(code) => code,
        Err(err) => {
            if use_json {
                eprintln!(
                    "[{{\"code\":\"OPM5000\",\"severity\":\"error\",\"location\":{{\"file\":\"{}\",\"line\":1,\"column\":1,\"span_length\":1}},\"message\":\"Failed to read source file: {}\",\"remediation\":\"Verify the file path and read permissions.\"}}]",
                    file_path, err
                );
            } else {
                eprintln!("[Error] Failed to read source file '{}': {}", file_path, err);
            }
            process::exit(1);
        }
    };

    let mut collector = DiagnosticsCollector::new();

    // 2. Tokenize source code
    let mut lexer = Lexer::new(&source_code, file_path);
    let tokens = lexer.tokenize(&mut collector);

    if collector.has_errors() {
        report_diagnostics(&collector, &source_code, use_json);
        process::exit(1);
    }

    // 3. Parse AST structures
    let mut parser = Parser::new(tokens, file_path, collector);
    let ast_res = parser.parse_source_file();

    if ast_res.is_err() || parser.diagnostics.has_errors() {
        report_diagnostics(&parser.diagnostics, &source_code, use_json);
        process::exit(1);
    }

    let ast = ast_res.unwrap();

    // 4. Perform semantic verification
    let mut analyzer = SemanticAnalyzer::new(file_path, parser.diagnostics);
    analyzer.analyze(&ast);

    if analyzer.diagnostics.has_errors() {
        report_diagnostics(&analyzer.diagnostics, &source_code, use_json);
        process::exit(1);
    }

    // 5. Build Native Target Binaries or Run Interpreter
    if let Some(bin_path) = bin_out_path {
        // Build targets: emit standard LLVM IR (.ll) alongside binary executable
        let ir_path = format!("{}.ll", bin_path);
        
        if !use_json {
            println!("[+] Compiling OriginPM source to LLVM IR...");
        }

        match compile_to_native(&ast, &ir_path, &bin_path) {
            Ok(_) => {
                if use_json {
                    let success_res = serde_json::json!({
                        "status": "success",
                        "ir_file": ir_path,
                        "binary_file": bin_path
                    });
                    println!("{}", serde_json::to_string_pretty(&success_res).unwrap());
                } else {
                    println!("[+] Compilation succeeded!");
                    println!("[+] LLVM IR emitted: {}", ir_path);
                    println!("[+] Native binary linked: {}", bin_path);
                }
            }
            Err(err) => {
                // If clang missing is the cause, the IR file was written successfully
                if use_json {
                    eprintln!(
                        "[{{\"code\":\"OPM5002\",\"severity\":\"error\",\"location\":{{\"file\":\"{}\",\"line\":1,\"column\":1,\"span_length\":1}},\"message\":\"Native link failure: {}\",\"remediation\":\"Verify clang install.\"}}]",
                        file_path, err.replace("\n", " ")
                    );
                } else {
                    eprintln!("\n[!] Compilation Completed with Linker Warnings:\n{}", err);
                    if err.contains("C-linker compiler toolchain 'clang' is missing") {
                        println!("[+] Success: LLVM IR assembly has been successfully written to disk: {}", ir_path);
                    }
                }
                process::exit(1);
            }
        }
    } else {
        // Fallback to Tree-Walk Interpreter execution
        let mut env = Rc::new(RefCell::new(Environment::new()));
        register_builtins(&mut env.borrow_mut());

        let mut eval = Evaluator::new(env);
        match eval.evaluate_source_file(&ast) {
            Ok(val) => {
                if use_json {
                    let json_res = serde_json::json!({
                        "status": "success",
                        "return_value": val.to_display_string()
                    });
                    println!("{}", serde_json::to_string_pretty(&json_res).unwrap());
                } else {
                    println!("Execution finished successfully.");
                    if val.type_name() != "None" {
                        println!("Main returned: {:?}", val);
                    }
                }
            }
            Err(err) => {
                let diag = err.to_diagnostic(file_path);
                let mut temp_collector = DiagnosticsCollector::new();
                temp_collector.emit(diag);
                report_diagnostics(&temp_collector, &source_code, use_json);
                process::exit(1);
            }
        }
    }
}

fn report_diagnostics(collector: &DiagnosticsCollector, source_code: &str, use_json: bool) {
    if use_json {
        eprintln!("{}", collector.to_json());
    } else {
        eprintln!("{}", collector.render_to_console(source_code));
    }
}

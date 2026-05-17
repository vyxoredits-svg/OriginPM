use std::rc::Rc;
use std::cell::RefCell;
use crate::common::Span;
use crate::lexer::{Lexer, TokenType};
use crate::parser::Parser;
use crate::semantic::SemanticAnalyzer;
use crate::diagnostics::DiagnosticsCollector;
use crate::interpreter::{Environment, Evaluator, Value, register_builtins};
use crate::backend::lowering::lower_module;

#[test]
fn test_unicode_lexer() {
    let source = "module Examples.Unicode\nlet name = \"Origin±\"";
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let tokens = lexer.tokenize(&mut collector);

    assert!(!collector.has_errors(), "Lexer generated unexpected errors: {}", collector.render_to_console(source));
    
    // Check key tokens
    assert_eq!(tokens[0].token_type, TokenType::Module);
    assert_eq!(tokens[4].token_type, TokenType::Let);
    assert_eq!(tokens[5].token_type, TokenType::Identifier("name".to_string()));
    assert_eq!(tokens[6].token_type, TokenType::Assign);
    assert_eq!(tokens[7].token_type, TokenType::StringLiteral("Origin±".to_string()));
}

#[test]
fn test_indentation_block_tokens() {
    let source = "module Examples.Nesting\nfunction start():\n    let val = 42\n    return val";
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let tokens = lexer.tokenize(&mut collector);

    assert!(!collector.has_errors(), "Lexer indentation failed: {}", collector.render_to_console(source));

    // Verify visual boundaries
    let token_types: Vec<TokenType> = tokens.iter().map(|t| t.token_type.clone()).collect();
    
    // Ensure INDENT is placed after colon and newline, and OUTDENT before EOF
    assert!(token_types.contains(&TokenType::Indent));
    assert!(token_types.contains(&TokenType::Outdent));
    assert_eq!(*token_types.last().unwrap(), TokenType::Eof);
}

#[test]
fn test_tab_rejection_error() {
    let source = "module Examples.Tabs\n\tlet val = 42";
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let _ = lexer.tokenize(&mut collector);

    assert!(collector.has_errors(), "Lexer must fail on tab characters.");
    let report = collector.render_to_console(source);
    assert!(report.contains("OPM1003"), "Expected OPM1003 tab spacing error.");
}

#[test]
fn test_expression_precedence_parsing() {
    let source = "module Examples.Math\nlet result = 1 + 2 * 3";
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let tokens = lexer.tokenize(&mut collector);
    
    let mut parser = Parser::new(tokens, "test.opm", collector);
    let ast_res = parser.parse_source_file();

    assert!(ast_res.is_ok(), "Parser failed.");
}

#[test]
fn test_error_recovery_synchronization() {
    let source = "module Examples.Recovery\nlet mut = 10\nlet val = 20";
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let tokens = lexer.tokenize(&mut collector);

    let mut parser = Parser::new(tokens, "test.opm", collector);
    let ast_res = parser.parse_source_file();

    assert!(ast_res.is_ok(), "Parser did not recover from errors.");
    assert!(parser.diagnostics.has_errors(), "Expected parser syntax error reporting.");
}

#[test]
fn test_semantic_name_resolution() {
    let source = "module Examples.Semantics\nfunction main():\n    let mut x = 10\n    x = 20\n    y = 30"; // y is undeclared
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let tokens = lexer.tokenize(&mut collector);

    let mut parser = Parser::new(tokens, "test.opm", collector);
    let ast = parser.parse_source_file().unwrap();

    let mut analyzer = SemanticAnalyzer::new("test.opm", parser.diagnostics);
    analyzer.analyze(&ast);

    assert!(analyzer.diagnostics.has_errors(), "Expected semantic errors.");
    let reports = analyzer.diagnostics.render_to_console(source);
    assert!(reports.contains("OPM2002"), "Expected OPM2002 undeclared variable error.");
}

// --- Interpreter & Execution Tests ---

#[test]
fn test_interpreter_variable_eval() {
    let source = "module Test\nfunction main() -> Int:\n    let mut x = 5\n    x = x + 10\n    return x";
    let mut collector = DiagnosticsCollector::new();
    let mut lexer = Lexer::new(source, "test.opm");
    let tokens = lexer.tokenize(&mut collector);

    let mut parser = Parser::new(tokens, "test.opm", collector);
    let ast = parser.parse_source_file().expect("Parsing failed.");

    let mut analyzer = SemanticAnalyzer::new("test.opm", parser.diagnostics);
    analyzer.analyze(&ast);
    assert!(!analyzer.diagnostics.has_errors(), "Semantic errors.");

    let mut env = Rc::new(RefCell::new(Environment::new()));
    register_builtins(&mut env.borrow_mut());

    let mut eval = Evaluator::new(env);
    let result = eval.evaluate_source_file(&ast).expect("Execution failed.");

    match result {
        Value::Int(val) => assert_eq!(val, 15),
        _ => panic!("Expected Int(15), found {:?}", result),
    }
}

#[test]
fn test_interpreter_logical_eval() {
    let source = "module Test\nfunction main() -> Bool:\n    let flag = True and False\n    return flag";
    let mut collector = DiagnosticsCollector::new();
    let lexer_tokens = Lexer::new(source, "test.opm").tokenize(&mut collector);
    let ast = Parser::new(lexer_tokens, "test.opm", collector).parse_source_file().unwrap();

    let mut env = Rc::new(RefCell::new(Environment::new()));
    register_builtins(&mut env.borrow_mut());
    
    let mut eval = Evaluator::new(env);
    let result = eval.evaluate_source_file(&ast).unwrap();

    match result {
        Value::Bool(b) => assert_eq!(b, false),
        _ => panic!("Expected Bool(false), found {:?}", result),
    }
}

#[test]
fn test_interpreter_pattern_matching() {
    let source = "module Test\nfunction main() -> Int:\n    let opt = Some(42)\n    match opt:\n        Some(val):\n            return val\n        None:\n            return 0";
    let mut collector = DiagnosticsCollector::new();
    let lexer_tokens = Lexer::new(source, "test.opm").tokenize(&mut collector);
    let ast = Parser::new(lexer_tokens, "test.opm", collector).parse_source_file().unwrap();

    let mut env = Rc::new(RefCell::new(Environment::new()));
    register_builtins(&mut env.borrow_mut());
    
    let mut eval = Evaluator::new(env);
    let result = eval.evaluate_source_file(&ast).unwrap();

    match result {
        Value::Int(val) => assert_eq!(val, 42),
        _ => panic!("Expected Int(42), found {:?}", result),
    }
}

#[test]
fn test_interpreter_builtin_cast() {
    let source = "module Test\nfunction main() -> Int:\n    let val = int(\"123\") + int(1.5)\n    return val";
    let mut collector = DiagnosticsCollector::new();
    let lexer_tokens = Lexer::new(source, "test.opm").tokenize(&mut collector);
    let ast = Parser::new(lexer_tokens, "test.opm", collector).parse_source_file().unwrap();

    let mut env = Rc::new(RefCell::new(Environment::new()));
    register_builtins(&mut env.borrow_mut());
    
    let mut eval = Evaluator::new(env);
    let result = eval.evaluate_source_file(&ast).unwrap();

    match result {
        Value::Int(val) => assert_eq!(val, 124),
        _ => panic!("Expected Int(124), found {:?}", result),
    }
}

// --- LLVM Native Backend Tests ---

#[test]
fn test_backend_expression_lowering() {
    let source = "module Test\nfunction main() -> Int:\n    let val = 1 + 2 * 3\n    return val";
    let mut collector = DiagnosticsCollector::new();
    let lexer_tokens = Lexer::new(source, "test.opm").tokenize(&mut collector);
    let ast = Parser::new(lexer_tokens, "test.opm", collector).parse_source_file().unwrap();

    let ir_assembly = lower_module(&ast).expect("LLVM lowering failed.");

    // Verify datalayout triple and standard arithmetic lowering to SSA
    assert!(ir_assembly.contains("target datalayout ="), "Missing datalayout.");
    assert!(ir_assembly.contains("mul i64 2, 3"), "Precedence climbing order failed: 2 * 3 missing in SSA.");
    assert!(ir_assembly.contains("add i64 1,"), "Precedence climbing order failed: 1 + (2 * 3) addition missing in SSA.");
    assert!(ir_assembly.contains("ret i64"), "Missing function return lowering.");
}

#[test]
fn test_backend_control_flow_lowering() {
    let source = "module Test\nfunction main() -> Int:\n    let mut x = 5\n    if True:\n        x = 10\n    else:\n        x = 20\n    return x";
    let mut collector = DiagnosticsCollector::new();
    let lexer_tokens = Lexer::new(source, "test.opm").tokenize(&mut collector);
    let ast = Parser::new(lexer_tokens, "test.opm", collector).parse_source_file().unwrap();

    let ir_assembly = lower_module(&ast).expect("LLVM lowering failed.");

    // Verify SSA branch structures
    assert!(ir_assembly.contains("br i1 1, label %label_1, label %label_2"), "Conditional branch br instruction missing.");
    assert!(ir_assembly.contains("label_1:"), "Missing label_1 then block target.");
    assert!(ir_assembly.contains("label_2:"), "Missing label_2 else block target.");
    assert!(ir_assembly.contains("label_3:"), "Missing label_3 merge block junction.");
    assert!(ir_assembly.contains("br label %label_3"), "Unconditional block exit jumps missing.");
}

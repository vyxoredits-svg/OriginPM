use std::collections::HashMap;
use crate::common::Span;
use crate::ast::*;
use crate::diagnostics::DiagnosticsCollector;

/// Represents logical types of symbols resolvable in compile scopes.
#[derive(Debug, Clone)]
pub enum Symbol {
    Variable {
        is_mutable: bool,
        type_sig: Option<TypeSignature>,
    },
    Function {
        is_async: bool,
        parameters: Vec<Parameter>,
        return_type: Option<TypeSignature>,
    },
    Type {
        generic_params: Vec<String>,
        has_variants: bool,
    },
}

/// Represents nested naming scope symbol tables.
#[derive(Debug, Clone)]
pub struct SymbolTable {
    scopes: Vec<HashMap<String, Symbol>>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    /// Pushes a new nested scope boundary.
    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    /// Pops the active scope boundary.
    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    /// Inserts a new symbol into the active innermost scope block.
    /// Returns `true` if successful, or `false` if the symbol already exists in this scope.
    pub fn insert(&mut self, name: String, symbol: Symbol) -> bool {
        if let Some(active_scope) = self.scopes.last_mut() {
            if active_scope.contains_key(&name) {
                false
            } else {
                active_scope.insert(name, symbol);
                true
            }
        } else {
            false
        }
    }

    /// Looks up a symbol key in active scope hierarchies (innermost first).
    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        for scope in self.scopes.iter().rev() {
            if let Some(sym) = scope.get(name) {
                return Some(sym);
            }
        }
        None
    }
}

/// Semantic analyzer scafolding.
pub struct SemanticAnalyzer {
    pub symbol_table: SymbolTable,
    file: String,
    pub diagnostics: DiagnosticsCollector,
}

impl SemanticAnalyzer {
    /// Creates a new SemanticAnalyzer instance.
    pub fn new(file: &str, diagnostics: DiagnosticsCollector) -> Self {
        Self {
            symbol_table: SymbolTable::new(),
            file: file.to_string(),
            diagnostics,
        }
    }

    /// Performs semantic analysis and name resolution checking on the parsed AST.
    pub fn analyze(&mut self, ast: &SourceFile) {
        // Register top-level module declarations in root scope
        for decl in &ast.declarations {
            match decl {
                Declaration::Type(ref type_decl) => {
                    let has_variants = !type_decl.union_variants.is_empty();
                    let success = self.symbol_table.insert(
                        type_decl.name.clone(),
                        Symbol::Type {
                            generic_params: type_decl.generic_params.clone(),
                            has_variants,
                        },
                    );
                    if !success {
                        self.emit_error(
                            "OPM2002",
                            type_decl.span,
                            format!("Redeclaration of type symbol '{}' in module scope.", type_decl.name),
                            "Rename the custom type to avoid namespace collision.".to_string(),
                        );
                    }
                }
                Declaration::Function(ref func_decl) => {
                    let success = self.symbol_table.insert(
                        func_decl.name.clone(),
                        Symbol::Function {
                            is_async: func_decl.is_async,
                            parameters: func_decl.parameters.clone(),
                            return_type: func_decl.return_type.clone(),
                        },
                    );
                    if !success {
                        self.emit_error(
                            "OPM2002",
                            func_decl.span,
                            format!("Redeclaration of function symbol '{}' in module scope.", func_decl.name),
                            "Choose a unique name or organize functions in separate logical modules.".to_string(),
                        );
                    }
                }
            }
        }

        // Deep semantic verification of declaration bodies
        for decl in &ast.declarations {
            self.analyze_declaration(decl);
        }
    }

    fn analyze_declaration(&mut self, decl: &Declaration) {
        match decl {
            Declaration::Type(_) => {
                // Type declarations packing verified during initialization
            }
            Declaration::Function(ref func_decl) => {
                self.symbol_table.push_scope();

                // Register function parameters into scoped table
                for param in &func_decl.parameters {
                    let success = self.symbol_table.insert(
                        param.name.clone(),
                        Symbol::Variable {
                            is_mutable: param.is_mutable,
                            type_sig: Some(param.signature.clone()),
                        },
                    );
                    if !success {
                        self.emit_error(
                            "OPM2002",
                            param.span,
                            format!("Duplicate parameter name '{}' in function signature.", param.name),
                            "Ensure parameter names inside function declarations are unique.".to_string(),
                        );
                    }
                }

                // Analyze statements inside function body
                for stmt in &func_decl.body {
                    self.analyze_statement(stmt);
                }

                self.symbol_table.pop_scope();
            }
        }
    }

    fn analyze_statement(&mut self, stmt: &Statement) {
        match stmt {
            Statement::LetBinding(ref binding) => {
                self.analyze_expression(&binding.initializer);
                
                let success = self.symbol_table.insert(
                    binding.name.clone(),
                    Symbol::Variable {
                        is_mutable: binding.is_mutable,
                        type_sig: binding.type_annotation.clone(),
                    },
                );

                if !success {
                    self.emit_error(
                        "OPM2002",
                        binding.span,
                        format!("Variable redeclaration: Name '{}' is already bound in this local scope.", binding.name),
                        "Use mutation 'mut' or choose a different name for the local binding.".to_string(),
                    );
                }
            }
            Statement::Assignment { ref target, ref value, .. } => {
                self.analyze_expression(target);
                self.analyze_expression(value);

                // Verify mutability bounds of targets
                if let Expression::Identifier { ref name, span } = target {
                    match self.symbol_table.lookup(name) {
                        Some(Symbol::Variable { is_mutable: false, .. }) => {
                            self.emit_error(
                                "OPM3001",
                                *span,
                                format!("Cannot assign to immutable local variable binding '{}'.", name),
                                "Add the 'mut' keyword qualifier to the variable declaration let mut.".to_string(),
                            );
                        }
                        None => {
                            self.emit_error(
                                "OPM2002",
                                *span,
                                format!("Use of undeclared variable binding '{}' in assignment.", name),
                                "Declare the variable using 'let' before assigning a value.".to_string(),
                            );
                        }
                        _ => {}
                    }
                }
            }
            Statement::Return { ref value, .. } => {
                if let Some(ref expr) = value {
                    self.analyze_expression(expr);
                }
            }
            Statement::Expression(ref expr) => {
                self.analyze_expression(expr);
            }
            Statement::If(ref if_stmt) => {
                self.analyze_expression(&if_stmt.condition);
                
                self.symbol_table.push_scope();
                for s in &if_stmt.then_branch {
                    self.analyze_statement(s);
                }
                self.symbol_table.pop_scope();

                for (cond, branch) in &if_stmt.else_ifs {
                    self.analyze_expression(cond);
                    self.symbol_table.push_scope();
                    for s in branch {
                        self.analyze_statement(s);
                    }
                    self.symbol_table.pop_scope();
                }

                if let Some(ref branch) = if_stmt.else_branch {
                    self.symbol_table.push_scope();
                    for s in branch {
                        self.analyze_statement(s);
                    }
                    self.symbol_table.pop_scope();
                }
            }
            Statement::While(ref while_stmt) => {
                self.analyze_expression(&while_stmt.condition);
                self.symbol_table.push_scope();
                for s in &while_stmt.body {
                    self.analyze_statement(s);
                }
                self.symbol_table.pop_scope();
            }
            Statement::Match(ref match_stmt) => {
                self.analyze_expression(&match_stmt.discriminant);
                for case in &match_stmt.cases {
                    self.symbol_table.push_scope();
                    
                    // Bind pattern fields in case scope
                    match &case.pattern {
                        MatchPattern::Identifier { name } => {
                            self.symbol_table.insert(
                                name.clone(),
                                Symbol::Variable { is_mutable: false, type_sig: None },
                            );
                        }
                        MatchPattern::Tagged { bindings, .. } => {
                            for b in bindings {
                                self.symbol_table.insert(
                                    b.clone(),
                                    Symbol::Variable { is_mutable: false, type_sig: None },
                                );
                            }
                        }
                    }

                    for s in &case.body {
                        self.analyze_statement(s);
                    }
                    self.symbol_table.pop_scope();
                }
            }
            _ => {}
        }
    }

    fn analyze_expression(&mut self, expr: &Expression) {
        match expr {
            Expression::Identifier { ref name, span } => {
                if self.symbol_table.lookup(name).is_none() {
                    self.emit_error(
                        "OPM2002",
                        *span,
                        format!("Use of undeclared identifier or symbol '{}'.", name),
                        "Verify spelling or declare the identifier before referencing it.".to_string(),
                    );
                }
            }
            Expression::Binary { ref left, ref right, .. } => {
                self.analyze_expression(left);
                self.analyze_expression(right);
            }
            Expression::Unary { ref operand, .. } => {
                self.analyze_expression(operand);
            }
            Expression::Call { ref callee, ref arguments, .. } => {
                self.analyze_expression(callee);
                for arg in arguments {
                    self.analyze_expression(&arg.value);
                }
            }
            Expression::Index { ref target, ref index, .. } => {
                self.analyze_expression(target);
                self.analyze_expression(index);
            }
            Expression::Array { ref elements, .. } => {
                for el in elements {
                    self.analyze_expression(el);
                }
            }
            _ => {}
        }
    }

    fn emit_error(&mut self, code: &str, span: Span, message: String, remediation: String) {
        self.diagnostics.emit_error(code, &self.file, span, message, remediation);
    }
}

use crate::common::{Position, Span};
use crate::lexer::{Token, TokenType};
use crate::ast::*;
use crate::diagnostics::DiagnosticsCollector;

/// The parser state coordinator.
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    file: String,
    pub diagnostics: DiagnosticsCollector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    None = 0,
    Logical = 1,    // and, or
    Comparison = 2, // ==, !=, <, <=, >, >=
    Sum = 3,        // +, -
    Product = 4,    // *, /, %
    Unary = 5,      // not, -
    Call = 6,       // . (method), ( (call), [ (index)
}

impl Parser {
    /// Creates a new Parser instance.
    pub fn new(tokens: Vec<Token>, file: &str, diagnostics: DiagnosticsCollector) -> Self {
        Self {
            tokens,
            current: 0,
            file: file.to_string(),
            diagnostics,
        }
    }

    /// Entry point to parse a full OriginPM source module.
    pub fn parse_source_file(&mut self) -> Result<SourceFile, ()> {
        self.skip_statement_boundaries();
        
        let module = self.parse_module_declaration()?;
        self.skip_statement_boundaries();

        let mut imports = Vec::new();
        while self.check_any(&[TokenType::Import]) {
            match self.parse_import_declaration() {
                Ok(imp) => imports.push(imp),
                Err(_) => {
                    self.synchronize();
                    self.skip_statement_boundaries();
                }
            }
            self.skip_statement_boundaries();
        }

        let mut declarations = Vec::new();
        while !self.is_at_end() {
            match self.parse_declaration() {
                Ok(decl) => declarations.push(decl),
                Err(_) => {
                    self.synchronize();
                    self.skip_statement_boundaries();
                }
            }
            self.skip_statement_boundaries();
        }

        Ok(SourceFile {
            module,
            imports,
            declarations,
        })
    }

    // --- Declarations Parsing ---

    fn parse_module_declaration(&mut self) -> Result<ModuleDeclaration, ()> {
        let start_tok = self.expect(TokenType::Module, "OPM1001", "Expected 'module' statement at beginning of file.")?;
        
        let mut path = Vec::new();
        let path_start = self.peek().span;
        
        loop {
            let ident_tok = self.expect_identifier("OPM1001", "Expected module name namespace identifier.")?;
            path.push(ident_tok);
            
            if self.match_token(TokenType::Dot) {
                continue;
            } else {
                break;
            }
        }
        
        let end_span = Span::new(path_start.start, self.peek().span.start);
        self.expect_statement_boundary("Expected newline after module declaration.")?;
        
        Ok(ModuleDeclaration {
            path,
            span: start_tok.span.union(end_span),
        })
    }

    fn parse_import_declaration(&mut self) -> Result<ImportDeclaration, ()> {
        let start_tok = self.expect(TokenType::Import, "OPM1001", "Expected 'import' statement.")?;
        
        let mut path = Vec::new();
        let path_start = self.peek().span;
        
        loop {
            let ident_tok = self.expect_identifier("OPM1001", "Expected import namespace identifier.")?;
            path.push(ident_tok);
            
            if self.match_token(TokenType::Dot) {
                continue;
            } else {
                break;
            }
        }

        let mut version = None;
        let mut capabilities = Vec::new();

        if self.match_token(TokenType::Colon) {
            self.expect(TokenType::Newline, "OPM1002", "Expected newline after colon to start capability block.")?;
            self.expect(TokenType::Indent, "OPM1004", "Expected indentation start of capability block.")?;

            while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                self.skip_statement_boundaries();
                let key_span = self.peek().span;
                let key_name = self.expect_identifier("OPM1001", "Expected capability key attribute.")?;
                
                self.expect(TokenType::Colon, "OPM1001", "Expected ':' after capability attribute key.")?;

                match key_name.as_str() {
                    "version" => {
                        let ver_tok = self.expect_string_literal("OPM1001", "Expected version string.")?;
                        version = Some(ver_tok);
                    }
                    "capabilities" => {
                        self.expect(TokenType::LBracket, "OPM1001", "Expected '[' to list capability permissions.")?;
                        if !self.check_any(&[TokenType::RBracket]) {
                            loop {
                                let cap = self.expect_identifier("OPM1001", "Expected capability identifier.")?;
                                capabilities.push(cap);
                                if self.match_token(TokenType::Comma) {
                                    continue;
                                } else {
                                    break;
                                }
                            }
                        }
                        self.expect(TokenType::RBracket, "OPM1001", "Expected ']' to close capability block.")?;
                    }
                    _ => {
                        self.emit_error("OPM1001", key_span, format!("Invalid import capability attribute key '{}'.", key_name), "Remove or replace with 'version' or 'capabilities'.".to_string());
                        return Err(());
                    }
                }
                self.expect_statement_boundary("Expected newline after capability attribute line.")?;
            }

            self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close capability block.")?;
        }

        self.expect_statement_boundary("Expected newline after import statement.")?;

        let end_span = Span::new(path_start.start, self.peek().span.start);
        Ok(ImportDeclaration {
            path,
            version,
            capabilities,
            span: start_tok.span.union(end_span),
        })
    }

    fn parse_declaration(&mut self) -> Result<Declaration, ()> {
        let is_public = self.match_token(TokenType::Pub);
        
        if self.check(TokenType::Type) {
            let type_decl = self.parse_type_declaration(is_public)?;
            Ok(Declaration::Type(type_decl))
        } else if self.check_any(&[TokenType::Async, TokenType::Function]) {
            let func_decl = self.parse_function_declaration(is_public)?;
            Ok(Declaration::Function(func_decl))
        } else {
            let span = self.peek().span;
            self.emit_error("OPM1001", span, "Expected declaration ('type' or 'function').".to_string(), "Verify that your statement starts with the 'type' or 'function' keywords.".to_string());
            Err(())
        }
    }

    fn parse_type_declaration(&mut self, is_public: bool) -> Result<TypeDeclaration, ()> {
        let start_tok = self.expect(TokenType::Type, "OPM1001", "Expected 'type' keyword.")?;
        let name = self.expect_identifier("OPM1001", "Expected type name.")?;
        
        let mut generic_params = Vec::new();
        if self.match_token(TokenType::LBracket) {
            loop {
                let param = self.expect_identifier("OPM1001", "Expected generic type identifier.")?;
                generic_params.push(param);
                if self.match_token(TokenType::Comma) {
                    continue;
                } else {
                    break;
                }
            }
            self.expect(TokenType::RBracket, "OPM1001", "Expected ']' to close generic parameters.")?;
        }

        self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate nominal type block.")?;
        self.expect(TokenType::Newline, "OPM1002", "Expected newline to start nesting block.")?;
        self.expect(TokenType::Indent, "OPM1004", "Expected indentation start of type block.")?;

        let mut fields = Vec::new();
        let mut union_variants = Vec::new();

        while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
            self.skip_statement_boundaries();
            if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                break;
            }

            let start_item_tok = self.peek().clone();
            
            // If the identifier starts with an UpperCase letter, it's a tagged union variant
            if let TokenType::Identifier(ref ident_name) = start_item_tok.token_type {
                let is_variant = ident_name.chars().next().map_or(false, |c| c.is_uppercase());
                
                if is_variant {
                    self.advance(); // consume identifier
                    let mut variant_fields = None;
                    if self.match_token(TokenType::LParen) {
                        let mut fields_list = Vec::new();
                        loop {
                            let field_sig = self.parse_type_signature()?;
                            fields_list.push(field_sig);
                            if self.match_token(TokenType::Comma) {
                                continue;
                            } else {
                                break;
                            }
                        }
                        self.expect(TokenType::RParen, "OPM1001", "Expected ')' to close variant parameters.")?;
                        variant_fields = Some(fields_list);
                    }
                    
                    self.expect_statement_boundary("Expected newline after tagged union variant.")?;
                    union_variants.push(UnionVariant {
                        name: ident_name.clone(),
                        fields: variant_fields,
                        span: start_item_tok.span.union(self.peek().span),
                    });
                } else {
                    // Otherwise it's a standard camelCase struct field
                    self.advance(); // consume identifier
                    self.expect(TokenType::Colon, "OPM1001", "Expected ':' after struct field name.")?;
                    let signature = self.parse_type_signature()?;
                    self.expect_statement_boundary("Expected newline after struct field declaration.")?;
                    
                    fields.push(StructField {
                        name: ident_name.clone(),
                        signature,
                        span: start_item_tok.span.union(self.peek().span),
                    });
                }
            } else {
                let span = self.peek().span;
                self.emit_error("OPM1001", span, "Expected struct field camelCase or union variant PascalCase name.".to_string(), "Verify the identifier's capitalization.".to_string());
                return Err(());
            }
        }

        self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close type block.")?;

        Ok(TypeDeclaration {
            name,
            is_public,
            generic_params,
            fields,
            union_variants,
            span: start_tok.span.union(self.peek().span),
        })
    }

    fn parse_function_declaration(&mut self, is_public: bool) -> Result<FunctionDeclaration, ()> {
        let is_async = self.match_token(TokenType::Async);
        let start_tok = self.expect(TokenType::Function, "OPM1001", "Expected 'function' keyword.")?;
        
        // Ex: generateFibonacci or TcpListener.bind
        let mut name = self.expect_identifier("OPM1001", "Expected function identifier.")?;
        if self.match_token(TokenType::Dot) {
            let bound_name = self.expect_identifier("OPM1001", "Expected bound namespace function identifier.")?;
            name = format!("{}.{}", name, bound_name);
        }

        let mut generic_params = Vec::new();
        if self.match_token(TokenType::LBracket) {
            loop {
                let param = self.expect_identifier("OPM1001", "Expected generic parameter name.")?;
                generic_params.push(param);
                if self.match_token(TokenType::Comma) {
                    continue;
                } else {
                    break;
                }
            }
            self.expect(TokenType::RBracket, "OPM1001", "Expected ']' to close generic parameters.")?;
        }

        self.expect(TokenType::LParen, "OPM1001", "Expected '(' for parameters list.")?;
        
        let mut parameters = Vec::new();
        if !self.check(TokenType::RParen) {
            loop {
                let param_start = self.peek().span;
                let is_reference = self.match_token(TokenType::Mut); // or simple check? In OriginPM standard ref/mut are qualifiers
                
                // Let's parse ref and mut parameter flags
                let is_ref_flag = self.match_token(TokenType::Let); // wait let keyword represents immutable let, ref is reference
                let mut is_ref = false;
                let mut is_mut = false;

                if self.match_token(TokenType::Identifier("ref".to_string())) {
                    is_ref = true;
                    if self.match_token(TokenType::Mut) {
                        is_mut = true;
                    }
                } else if self.match_token(TokenType::Mut) {
                    is_mut = true;
                }

                let param_name = self.expect_identifier("OPM1001", "Expected parameter name.")?;
                self.expect(TokenType::Colon, "OPM1001", "Expected ':' parameter type annotation.")?;
                
                let signature = self.parse_type_signature()?;
                
                parameters.push(Parameter {
                    name: param_name,
                    is_reference: is_ref,
                    is_mutable: is_mut,
                    signature,
                    span: param_start.union(self.peek().span),
                });

                if self.match_token(TokenType::Comma) {
                    continue;
                } else {
                    break;
                }
            }
        }
        self.expect(TokenType::RParen, "OPM1001", "Expected ')' to close parameters list.")?;

        let mut return_type = None;
        if self.match_token(TokenType::Arrow) {
            return_type = Some(self.parse_type_signature()?);
        }

        self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate function block.")?;
        self.expect(TokenType::Newline, "OPM1002", "Expected newline after colon to initiate block.")?;
        self.expect(TokenType::Indent, "OPM1004", "Expected indentation start of function block.")?;

        let mut body = Vec::new();
        while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
            self.skip_statement_boundaries();
            if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                break;
            }
            match self.parse_statement() {
                Ok(stmt) => body.push(stmt),
                Err(_) => {
                    self.synchronize();
                    self.skip_statement_boundaries();
                }
            }
        }

        self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close function block.")?;

        Ok(FunctionDeclaration {
            name,
            is_public,
            is_async,
            generic_params,
            parameters,
            return_type,
            body,
            span: start_tok.span.union(self.peek().span),
        })
    }

    fn parse_type_signature(&mut self) -> Result<TypeSignature, ()> {
        let is_ref = self.match_token(TokenType::Identifier("ref".to_string()));
        let mut is_mut = false;
        
        if is_ref {
            if self.match_token(TokenType::Mut) {
                is_mut = true;
            }
            let inner = self.parse_type_signature()?;
            return Ok(TypeSignature::Reference {
                is_mutable: is_mut,
                inner: Box::new(inner),
            });
        }

        let type_name = self.expect_identifier("OPM1001", "Expected type name identifier.")?;
        
        if self.match_token(TokenType::LBracket) {
            let mut args = Vec::new();
            loop {
                let arg = self.parse_type_signature()?;
                args.push(arg);
                if self.match_token(TokenType::Comma) {
                    continue;
                } else {
                    break;
                }
            }
            self.expect(TokenType::RBracket, "OPM1001", "Expected ']' to close generic type arguments.")?;
            Ok(TypeSignature::Generic { name: type_name, args })
        } else {
            Ok(TypeSignature::Named { name: type_name })
        }
    }

    // --- Statements Parsing ---

    fn parse_statement(&mut self) -> Result<Statement, ()> {
        let start_tok = self.peek().clone();

        let stmt = match start_tok.token_type {
            TokenType::Let => {
                let binding = self.parse_let_binding()?;
                Statement::LetBinding(binding)
            }
            TokenType::Return => {
                self.advance();
                let mut value = None;
                if !self.check_statement_boundary() {
                    value = Some(self.parse_expression()?);
                }
                let span = start_tok.span.union(self.peek().span);
                self.expect_statement_boundary("Expected newline after return statement.")?;
                Statement::Return { value, span }
            }
            TokenType::Break => {
                self.advance();
                let span = start_tok.span;
                self.expect_statement_boundary("Expected newline after break statement.")?;
                Statement::Break { span }
            }
            TokenType::Continue => {
                self.advance();
                let span = start_tok.span;
                self.expect_statement_boundary("Expected newline after continue statement.")?;
                Statement::Continue { span }
            }
            TokenType::If => {
                let if_stmt = self.parse_if_statement()?;
                Statement::If(if_stmt)
            }
            TokenType::While => {
                let while_stmt = self.parse_while_statement()?;
                Statement::While(while_stmt)
            }
            TokenType::Match => {
                let match_stmt = self.parse_match_statement()?;
                Statement::Match(match_stmt)
            }
            _ => {
                // Expr assignment or simple expr statement
                let expr = self.parse_expression()?;
                
                if self.match_token(TokenType::Assign) {
                    let value = self.parse_expression()?;
                    let span = expr.span().union(self.peek().span);
                    self.expect_statement_boundary("Expected newline after assignment statement.")?;
                    Statement::Assignment { target: expr, value, span }
                } else {
                    let span = expr.span().union(self.peek().span);
                    self.expect_statement_boundary("Expected newline after expression statement.")?;
                    Statement::Expression(expr)
                }
            }
        };

        Ok(stmt)
    }

    fn parse_let_binding(&mut self) -> Result<LetBinding, ()> {
        let start_tok = self.expect(TokenType::Let, "OPM1001", "Expected 'let' binding keyword.")?;
        let is_mutable = self.match_token(TokenType::Mut);
        
        let var_name = self.expect_identifier("OPM1001", "Expected variable name.")?;
        
        let mut type_annotation = None;
        if self.match_token(TokenType::Colon) {
            type_annotation = Some(self.parse_type_signature()?);
        }

        self.expect(TokenType::Assign, "OPM1001", "Expected '=' in variable initializer assignment.")?;
        
        let initializer = self.parse_expression()?;
        self.expect_statement_boundary("Expected newline after variable binding.")?;

        Ok(LetBinding {
            name: var_name,
            is_mutable,
            type_annotation,
            initializer,
            span: start_tok.span.union(self.peek().span),
        })
    }

    fn parse_if_statement(&mut self) -> Result<IfStatement, ()> {
        let start_tok = self.expect(TokenType::If, "OPM1001", "Expected 'if' statement.")?;
        let condition = self.parse_expression()?;
        
        self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate conditional block.")?;
        self.expect(TokenType::Newline, "OPM1002", "Expected newline to start nesting block.")?;
        self.expect(TokenType::Indent, "OPM1004", "Expected indentation start of 'if' block.")?;

        let mut then_branch = Vec::new();
        while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
            self.skip_statement_boundaries();
            if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                break;
            }
            then_branch.push(self.parse_statement()?);
        }
        self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close conditional block.")?;
        self.skip_statement_boundaries();

        let mut else_ifs = Vec::new();
        let mut else_branch = None;

        while self.match_token(TokenType::Else) {
            if self.match_token(TokenType::If) {
                let else_if_cond = self.parse_expression()?;
                self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate 'else if' block.")?;
                self.expect(TokenType::Newline, "OPM1002", "Expected newline after 'else if' colon.")?;
                self.expect(TokenType::Indent, "OPM1004", "Expected indent start of 'else if' block.")?;

                let mut branch = Vec::new();
                while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                    self.skip_statement_boundaries();
                    if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                        break;
                    }
                    branch.push(self.parse_statement()?);
                }
                self.expect(TokenType::Outdent, "OPM1004", "Expected outdent close of 'else if' block.")?;
                self.skip_statement_boundaries();
                
                else_ifs.push((else_if_cond, branch));
            } else {
                self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate 'else' block.")?;
                self.expect(TokenType::Newline, "OPM1002", "Expected newline after 'else' colon.")?;
                self.expect(TokenType::Indent, "OPM1004", "Expected indent start of 'else' block.")?;

                let mut branch = Vec::new();
                while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                    self.skip_statement_boundaries();
                    if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                        break;
                    }
                    branch.push(self.parse_statement()?);
                }
                self.expect(TokenType::Outdent, "OPM1004", "Expected outdent close of 'else' block.")?;
                self.skip_statement_boundaries();
                
                else_branch = Some(branch);
                break; // 'else' completes the entire chain
            }
        }

        Ok(IfStatement {
            condition,
            then_branch,
            else_ifs,
            else_branch,
            span: start_tok.span.union(self.peek().span),
        })
    }

    fn parse_while_statement(&mut self) -> Result<WhileStatement, ()> {
        let start_tok = self.expect(TokenType::While, "OPM1001", "Expected 'while' keyword.")?;
        let condition = self.parse_expression()?;

        self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate loop block.")?;
        self.expect(TokenType::Newline, "OPM1002", "Expected newline after colon.")?;
        self.expect(TokenType::Indent, "OPM1004", "Expected indent start of 'while' block.")?;

        let mut body = Vec::new();
        while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
            self.skip_statement_boundaries();
            if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                break;
            }
            body.push(self.parse_statement()?);
        }

        self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close loop block.")?;

        Ok(WhileStatement {
            condition,
            body,
            span: start_tok.span.union(self.peek().span),
        })
    }

    fn parse_match_statement(&mut self) -> Result<MatchStatement, ()> {
        let start_tok = self.expect(TokenType::Match, "OPM1001", "Expected 'match' keyword.")?;
        let discriminant = self.parse_expression()?;

        self.expect(TokenType::Colon, "OPM1001", "Expected ':' to initiate match block.")?;
        self.expect(TokenType::Newline, "OPM1002", "Expected newline after colon.")?;
        self.expect(TokenType::Indent, "OPM1004", "Expected indent start of match block.")?;

        let mut cases = Vec::new();
        while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
            self.skip_statement_boundaries();
            if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                break;
            }

            let case_start = self.peek().span;
            let pattern = self.parse_match_pattern()?;
            self.expect(TokenType::Colon, "OPM1001", "Expected ':' after match pattern.")?;
            self.expect(TokenType::Newline, "OPM1002", "Expected newline to start match case block.")?;
            self.expect(TokenType::Indent, "OPM1004", "Expected indent start of case body.")?;

            let mut body = Vec::new();
            while !self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                self.skip_statement_boundaries();
                if self.check_any(&[TokenType::Outdent, TokenType::Eof]) {
                    break;
                }
                body.push(self.parse_statement()?);
            }
            self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close case body.")?;
            self.skip_statement_boundaries();

            cases.push(MatchCase {
                pattern,
                body,
                span: case_start.union(self.peek().span),
            });
        }

        self.expect(TokenType::Outdent, "OPM1004", "Expected outdent to close match block.")?;

        Ok(MatchStatement {
            discriminant,
            cases,
            span: start_tok.span.union(self.peek().span),
        })
    }

    fn parse_match_pattern(&mut self) -> Result<MatchPattern, ()> {
        let pattern_tok = self.expect_identifier("OPM1001", "Expected pattern identifier.")?;
        
        let is_variant = pattern_tok.chars().next().map_or(false, |c| c.is_uppercase());
        
        if is_variant {
            let mut bindings = Vec::new();
            if self.match_token(TokenType::LParen) {
                loop {
                    let bind = self.expect_identifier("OPM1001", "Expected pattern variant variable binding name.")?;
                    bindings.push(bind);
                    if self.match_token(TokenType::Comma) {
                        continue;
                    } else {
                        break;
                    }
                }
                self.expect(TokenType::RParen, "OPM1001", "Expected ')' to close variant bindings.")?;
            }
            Ok(MatchPattern::Tagged {
                variant_name: pattern_tok,
                bindings,
            })
        } else {
            Ok(MatchPattern::Identifier { name: pattern_tok })
        }
    }

    // --- Expressions Parsing (Precedence Climbing / Pratt) ---

    fn parse_expression(&mut self) -> Result<Expression, ()> {
        self.parse_expression_with_precedence(Precedence::None)
    }

    fn parse_expression_with_precedence(&mut self, min_precedence: Precedence) -> Result<Expression, ()> {
        let mut left = self.parse_prefix_expression()?;

        while !self.is_at_end() {
            let op_tok = self.peek().clone();
            let op_precedence = self.token_precedence(&op_tok.token_type);
            
            if op_precedence <= min_precedence {
                break;
            }

            self.advance(); // consume operator token

            left = self.parse_infix_expression(left, op_tok)?;
        }

        Ok(left)
    }

    fn parse_prefix_expression(&mut self) -> Result<Expression, ()> {
        let start_tok = self.peek().clone();

        match start_tok.token_type {
            TokenType::Identifier(ref name) => {
                self.advance();
                Ok(Expression::Identifier { name: name.clone(), span: start_tok.span })
            }
            TokenType::IntLiteral(val) => {
                self.advance();
                Ok(Expression::Literal { value: Literal::Int(val), span: start_tok.span })
            }
            TokenType::FloatLiteral(ref val) => {
                self.advance();
                Ok(Expression::Literal { value: Literal::Float(val.clone()), span: start_tok.span })
            }
            TokenType::StringLiteral(ref val) => {
                self.advance();
                Ok(Expression::Literal { value: Literal::String(val.clone()), span: start_tok.span })
            }
            TokenType::CharLiteral(val) => {
                self.advance();
                Ok(Expression::Literal { value: Literal::Char(val), span: start_tok.span })
            }
            TokenType::True => {
                self.advance();
                Ok(Expression::Literal { value: Literal::Bool(true), span: start_tok.span })
            }
            TokenType::False => {
                self.advance();
                Ok(Expression::Literal { value: Literal::Bool(false), span: start_tok.span })
            }
            TokenType::Minus | TokenType::Not => {
                self.advance();
                let op = match start_tok.token_type {
                    TokenType::Minus => "-".to_string(),
                    TokenType::Not => "not".to_string(),
                    _ => unreachable!(),
                };
                let operand = self.parse_expression_with_precedence(Precedence::Unary)?;
                let span = start_tok.span.union(operand.span());
                Ok(Expression::Unary { operator: op, operand: Box::new(operand), span })
            }
            TokenType::LParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(TokenType::RParen, "OPM1001", "Expected ')' to close parenthesis expression group.")?;
                Ok(expr)
            }
            TokenType::LBracket => {
                // Array Literal [1, 2, 3]
                self.advance();
                let mut elements = Vec::new();
                if !self.check(TokenType::RBracket) {
                    loop {
                        elements.push(self.parse_expression()?);
                        if self.match_token(TokenType::Comma) {
                            continue;
                        } else {
                            break;
                        }
                    }
                }
                let end_tok = self.expect(TokenType::RBracket, "OPM1001", "Expected ']' to close array literal.")?;
                Ok(Expression::Array {
                    elements,
                    span: start_tok.span.union(end_tok.span),
                })
            }
            _ => {
                let span = start_tok.span;
                self.emit_error("OPM1001", span, format!("Expected prefix expression expression term, found token '{:?}'.", start_tok.token_type), "Verify your expression syntax.".to_string());
                Err(())
            }
        }
    }

    fn parse_infix_expression(&mut self, left: Expression, op_tok: Token) -> Result<Expression, ()> {
        let op_precedence = self.token_precedence(&op_tok.token_type);

        match op_tok.token_type {
            // Function Call callee(args)
            TokenType::LParen => {
                let mut arguments = Vec::new();
                if !self.check(TokenType::RParen) {
                    loop {
                        let arg_start = self.peek().span;
                        let mut name = None;
                        
                        // Parse named parameters (e.g. host: "localhost")
                        if let TokenType::Identifier(ref param_name) = self.peek().token_type {
                            if self.peek_next().token_type == TokenType::Colon {
                                name = Some(param_name.clone());
                                self.advance(); // consume name
                                self.advance(); // consume ':'
                            }
                        }

                        let value = self.parse_expression()?;
                        arguments.push(Argument {
                            name,
                            value,
                            span: arg_start.union(self.peek().span),
                        });

                        if self.match_token(TokenType::Comma) {
                            continue;
                        } else {
                            break;
                        }
                    }
                }
                let end_tok = self.expect(TokenType::RParen, "OPM1001", "Expected ')' to close function call arguments.")?;
                let span = left.span().union(end_tok.span);
                Ok(Expression::Call {
                    callee: Box::new(left),
                    arguments,
                    span,
                })
            }
            // Array Index target[index]
            TokenType::LBracket => {
                let index_expr = self.parse_expression()?;
                let end_tok = self.expect(TokenType::RBracket, "OPM1001", "Expected ']' to close index.")?;
                let span = left.span().union(end_tok.span);
                Ok(Expression::Index {
                    target: Box::new(left),
                    index: Box::new(index_expr),
                    span,
                })
            }
            // Standard Binary Operators
            TokenType::Plus
            | TokenType::Minus
            | TokenType::Star
            | TokenType::Slash
            | TokenType::Percent
            | TokenType::Equal
            | TokenType::NotEqual
            | TokenType::Less
            | TokenType::LessEqual
            | TokenType::Greater
            | TokenType::GreaterEqual
            | TokenType::And
            | TokenType::Or => {
                let op = match op_tok.token_type {
                    TokenType::Plus => "+",
                    TokenType::Minus => "-",
                    TokenType::Star => "*",
                    TokenType::Slash => "/",
                    TokenType::Percent => "%",
                    TokenType::Equal => "==",
                    TokenType::NotEqual => "!=",
                    TokenType::Less => "<",
                    TokenType::LessEqual => "<=",
                    TokenType::Greater => ">",
                    TokenType::GreaterEqual => ">=",
                    TokenType::And => "and",
                    TokenType::Or => "or",
                    _ => unreachable!(),
                };
                let right = self.parse_expression_with_precedence(op_precedence)?;
                let span = left.span().union(right.span());
                Ok(Expression::Binary {
                    operator: op.to_string(),
                    left: Box::new(left),
                    right: Box::new(right),
                    span,
                })
            }
            _ => {
                let span = op_tok.span;
                self.emit_error("OPM1001", span, format!("Invalid operator token '{:?}' in infix position.", op_tok.token_type), "Verify mathematical logic syntax.".to_string());
                Err(())
            }
        }
    }

    fn token_precedence(&self, token_type: &TokenType) -> Precedence {
        match token_type {
            TokenType::Or | TokenType::And => Precedence::Logical,
            TokenType::Equal
            | TokenType::NotEqual
            | TokenType::Less
            | TokenType::LessEqual
            | TokenType::Greater
            | TokenType::GreaterEqual => Precedence::Comparison,
            TokenType::Plus | TokenType::Minus => Precedence::Sum,
            TokenType::Star | TokenType::Slash | TokenType::Percent => Precedence::Product,
            TokenType::LParen | TokenType::LBracket => Precedence::Call,
            _ => Precedence::None,
        }
    }

    // --- Parser Utility Helpers ---

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            let tok = self.tokens[self.current].clone();
            self.current += 1;
            tok
        } else {
            self.tokens.last().unwrap().clone()
        }
    }

    fn peek(&self) -> &Token {
        if self.current < self.tokens.len() {
            &self.tokens[self.current]
        } else {
            self.tokens.last().unwrap()
        }
    }

    fn peek_next(&self) -> &Token {
        if self.current + 1 < self.tokens.len() {
            &self.tokens[self.current + 1]
        } else {
            self.tokens.last().unwrap()
        }
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        self.peek().token_type == token_type
    }

    fn check_any(&self, types: &[TokenType]) -> bool {
        if self.is_at_end() {
            return false;
        }
        types.iter().any(|t| self.peek().token_type == *t)
    }

    fn match_token(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token_type: TokenType, code: &str, err_msg: &str) -> Result<Token, ()> {
        if self.check(token_type.clone()) {
            Ok(self.advance())
        } else {
            let span = self.peek().span;
            let token_desc = format!("Expected token '{:?}', found '{:?}'.", token_type, self.peek().token_type);
            self.emit_error(code, span, format!("{} {}", err_msg, token_desc), "Ensure compliance with syntax block layout.".to_string());
            Err(())
        }
    }

    fn expect_identifier(&mut self, code: &str, err_msg: &str) -> Result<String, ()> {
        let tok = self.peek().clone();
        if let TokenType::Identifier(ref name) = tok.token_type {
            self.advance();
            Ok(name.clone())
        } else {
            let span = tok.span;
            self.emit_error(code, span, format!("{} (Expected Identifier, found '{:?}').", err_msg, tok.token_type), "Verify spelling and spacing alignments.".to_string());
            Err(())
        }
    }

    fn expect_string_literal(&mut self, code: &str, err_msg: &str) -> Result<String, ()> {
        let tok = self.peek().clone();
        if let TokenType::StringLiteral(ref name) = tok.token_type {
            self.advance();
            Ok(name.clone())
        } else {
            let span = tok.span;
            self.emit_error(code, span, format!("{} (Expected StringLiteral, found '{:?}').", err_msg, tok.token_type), "Enclose literal parameter values inside double quotes.".to_string());
            Err(())
        }
    }

    fn check_statement_boundary(&self) -> bool {
        self.check_any(&[TokenType::Newline, TokenType::Outdent, TokenType::Eof])
    }

    fn expect_statement_boundary(&mut self, err_msg: &str) -> Result<(), ()> {
        if self.check_statement_boundary() {
            // Newlines can be safely consumed as statement markers
            if self.check(TokenType::Newline) {
                self.advance();
            }
            Ok(())
        } else {
            let span = self.peek().span;
            self.emit_error("OPM1002", span, format!("{} Found token '{:?}' in statement termination index.", err_msg, self.peek().token_type), "Insert a newline to separate statements or remove excess tokens.".to_string());
            Err(())
        }
    }

    fn skip_statement_boundaries(&mut self) {
        while self.check_any(&[TokenType::Newline]) {
            self.advance();
        }
    }

    /// Error Recovery synchronization: advances past tokens until a safe logical boundary.
    fn synchronize(&mut self) {
        self.advance();
        while !self.is_at_end() {
            if self.check_any(&[TokenType::Newline]) {
                self.advance();
                return;
            }

            match self.peek().token_type {
                TokenType::Let
                | TokenType::Function
                | TokenType::Type
                | TokenType::Module
                | TokenType::Import
                | TokenType::If
                | TokenType::While
                | TokenType::Match
                | TokenType::Return => return,
                _ => {}
            }
            self.advance();
        }
    }

    fn emit_error(&mut self, code: &str, span: Span, message: String, remediation: String) {
        self.diagnostics.emit_error(code, &self.file, span, message, remediation);
    }
}

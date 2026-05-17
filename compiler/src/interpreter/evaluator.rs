use std::rc::Rc;
use std::cell::RefCell;
use crate::ast::*;
use crate::common::Span;
use crate::interpreter::value::{Value, FunctionValue, OptionValue, ResultValue};
use crate::interpreter::environment::Environment;
use crate::interpreter::runtime_error::RuntimeError;

/// Core evaluation signals to propagate control flow changes out of statement blocks.
pub enum ControlFlow {
    None,
    Return(Value),
    Break,
    Continue,
}

/// The AST tree-walk evaluator.
pub struct Evaluator {
    pub environment: Rc<RefCell<Environment>>,
}

impl Evaluator {
    /// Creates a new Evaluator with an active environment.
    pub fn new(env: Rc<RefCell<Environment>>) -> Self {
        Self { environment: env }
    }

    /// Evaluates a full module source file.
    pub fn evaluate_source_file(&mut self, file: &SourceFile) -> Result<Value, RuntimeError> {
        // Register top-level functions and nominal types
        for decl in &file.declarations {
            self.evaluate_declaration(decl)?;
        }
        
        // Execute main entry point if present
        if let Some(main_sym) = self.environment.borrow().get("main") {
            if let Value::Function(func) = main_sym {
                let call_env = Rc::new(RefCell::new(Environment::with_parent(func.closure.clone())));
                let prev_env = self.environment.clone();
                self.environment = call_env;
                
                let mut ret_val = Value::None;
                for stmt in &func.body {
                    let (_, flow) = self.evaluate_statement(stmt)?;
                    if let ControlFlow::Return(val) = flow {
                        ret_val = val;
                        break;
                    }
                }
                
                self.environment = prev_env;
                return Ok(ret_val);
            }
        }

        Ok(Value::None)
    }

    /// Registers types and functions into the active scope.
    pub fn evaluate_declaration(&mut self, decl: &Declaration) -> Result<Value, RuntimeError> {
        match decl {
            Declaration::Type(ref type_decl) => {
                let has_variants = !type_decl.union_variants.is_empty();
                self.environment.borrow_mut().define(
                    type_decl.name.clone(),
                    Value::None, // Types act as structural metadata in tree-walk interpreter
                    type_decl.is_public,
                );
                
                // If this is a Tagged Union, register constructor helpers
                for variant in &type_decl.union_variants {
                    let var_name = variant.name.clone();
                    
                    // Simple constructor function binding
                    let closure_env = self.environment.clone();
                    let variant_constructor = Value::NativeFunction {
                        name: var_name.clone(),
                        func: move |args, _span| {
                            let boxed_args = args.clone();
                            // If args list has items, wrap them in Option/Result tags or simple boxed Array
                            Ok(Value::Result(Box::new(ResultValue::Ok(Box::new(Value::Array(boxed_args))))))
                        }
                    };
                    self.environment.borrow_mut().define(var_name, variant_constructor, false);
                }
            }
            Declaration::Function(ref func_decl) => {
                let func_val = Value::Function(FunctionValue {
                    name: func_decl.name.clone(),
                    parameters: func_decl.parameters.clone(),
                    body: func_decl.body.clone(),
                    closure: self.environment.clone(),
                });
                self.environment.borrow_mut().define(func_decl.name.clone(), func_val, false);
            }
        }
        Ok(Value::None)
    }

    /// Evaluates statements, propagating control signals.
    pub fn evaluate_statement(&mut self, stmt: &Statement) -> Result<(Value, ControlFlow), RuntimeError> {
        match stmt {
            Statement::LetBinding(ref binding) => {
                let val = self.evaluate_expression(&binding.initializer)?;
                self.environment.borrow_mut().define(binding.name.clone(), val, binding.is_mutable);
                Ok((Value::None, ControlFlow::None))
            }
            Statement::Assignment { ref target, ref value, span } => {
                let val = self.evaluate_expression(value)?;
                
                if let Expression::Identifier { ref name, .. } = target {
                    self.environment.borrow_mut().assign(name, val, *span)?;
                } else {
                    return Err(RuntimeError::new(
                        "OPM3001",
                        "Invalid assignment target.".to_string(),
                        *span,
                        "Assign values only to valid identifiers.".to_string(),
                    ));
                }
                
                Ok((Value::None, ControlFlow::None))
            }
            Statement::Return { ref value, .. } => {
                let val = match value {
                    Some(expr) => self.evaluate_expression(expr)?,
                    None => Value::None,
                };
                Ok((Value::None, ControlFlow::Return(val)))
            }
            Statement::Break { .. } => {
                Ok((Value::None, ControlFlow::Break))
            }
            Statement::Continue { .. } => {
                Ok((Value::None, ControlFlow::Continue))
            }
            Statement::Expression(ref expr) => {
                let val = self.evaluate_expression(expr)?;
                Ok((val, ControlFlow::None))
            }
            Statement::If(ref if_stmt) => {
                let cond_val = self.evaluate_expression(&if_stmt.condition)?;
                
                if self.is_truthy(&cond_val) {
                    let (val, flow) = self.execute_block(&if_stmt.then_branch)?;
                    return Ok((val, flow));
                }

                // Check else ifs
                for (cond, branch) in &if_stmt.else_ifs {
                    let c_val = self.evaluate_expression(cond)?;
                    if self.is_truthy(&c_val) {
                        let (val, flow) = self.execute_block(branch)?;
                        return Ok((val, flow));
                    }
                }

                // Check else
                if let Some(ref branch) = if_stmt.else_branch {
                    let (val, flow) = self.execute_block(branch)?;
                    return Ok((val, flow));
                }

                Ok((Value::None, ControlFlow::None))
            }
            Statement::While(ref while_stmt) => {
                loop {
                    let cond_val = self.evaluate_expression(&while_stmt.condition)?;
                    if !self.is_truthy(&cond_val) {
                        break;
                    }

                    let (_, flow) = self.execute_block(&while_stmt.body)?;
                    match flow {
                        ControlFlow::Return(val) => return Ok((Value::None, ControlFlow::Return(val))),
                        ControlFlow::Break => break,
                        ControlFlow::Continue => continue,
                        ControlFlow::None => {}
                    }
                }
                Ok((Value::None, ControlFlow::None))
            }
            Statement::Match(ref match_stmt) => {
                let disc_val = self.evaluate_expression(&match_stmt.discriminant)?;
                
                for case in &match_stmt.cases {
                    let mut is_match = false;
                    let mut bindings_map = Vec::new();

                    match &case.pattern {
                        MatchPattern::Identifier { name } => {
                            if name == "_" {
                                is_match = true;
                            } else {
                                is_match = true;
                                bindings_map.push((name.clone(), disc_val.clone()));
                            }
                        }
                        MatchPattern::Tagged { variant_name, bindings } => {
                            // Quick tag union value validations
                            if variant_name == "Some" {
                                if let Value::Option(OptionValue::Some(val)) = &disc_val {
                                    is_match = true;
                                    if !bindings.is_empty() {
                                        bindings_map.push((bindings[0].clone(), *val.clone()));
                                    }
                                }
                            } else if variant_name == "None" {
                                if let Value::Option(OptionValue::None) = &disc_val {
                                    is_match = true;
                                }
                            } else if variant_name == "Ok" {
                                if let Value::Result(ResultValue::Ok(val)) = &disc_val {
                                    is_match = true;
                                    if !bindings.is_empty() {
                                        bindings_map.push((bindings[0].clone(), *val.clone()));
                                    }
                                }
                            } else if variant_name == "Err" {
                                if let Value::Result(ResultValue::Err(val)) = &disc_val {
                                    is_match = true;
                                    if !bindings.is_empty() {
                                        bindings_map.push((bindings[0].clone(), *val.clone()));
                                    }
                                }
                            }
                        }
                    }

                    if is_match {
                        let case_env = Rc::new(RefCell::new(Environment::with_parent(self.environment.clone())));
                        for (k, v) in bindings_map {
                            case_env.borrow_mut().define(k, v, false);
                        }

                        let prev_env = self.environment.clone();
                        self.environment = case_env;

                        let mut ret_flow = (Value::None, ControlFlow::None);
                        for stmt in &case.body {
                            let res = self.evaluate_statement(stmt)?;
                            if let ControlFlow::None = res.1 {
                                continue;
                            } else {
                                ret_flow = res;
                                break;
                            }
                        }

                        self.environment = prev_env;
                        return Ok(ret_flow);
                    }
                }
                
                Ok((Value::None, ControlFlow::None))
            }
        }
    }

    /// Evaluates expressions.
    pub fn evaluate_expression(&mut self, expr: &Expression) -> Result<Value, RuntimeError> {
        match expr {
            Expression::Literal { ref value, .. } => match value {
                Literal::Int(val) => Ok(Value::Int(*val)),
                Literal::Float(val) => {
                    let parsed = val.parse::<f64>().unwrap_or(0.0);
                    Ok(Value::Float(parsed))
                }
                Literal::String(val) => Ok(Value::String(val.clone())),
                Literal::Char(val) => Ok(Value::Char(*val)),
                Literal::Bool(val) => Ok(Value::Bool(*val)),
            },
            Expression::Identifier { ref name, span } => {
                if let Some(val) = self.environment.borrow().get(name) {
                    Ok(val)
                } else {
                    // Option/Result special tagged constructor returns
                    if name == "Some" {
                        let closure_env = self.environment.clone();
                        return Ok(Value::NativeFunction {
                            name: "Some".to_string(),
                            func: |args, span| {
                                if args.is_empty() {
                                    return Ok(Value::Option(OptionValue::None));
                                }
                                Ok(Value::Option(OptionValue::Some(Box::new(args[0].clone()))))
                            }
                        });
                    } else if name == "None" {
                        return Ok(Value::Option(OptionValue::None));
                    } else if name == "Ok" {
                        return Ok(Value::NativeFunction {
                            name: "Ok".to_string(),
                            func: |args, _span| Ok(Value::Result(ResultValue::Ok(Box::new(args[0].clone()))))
                        });
                    } else if name == "Err" {
                        return Ok(Value::NativeFunction {
                            name: "Err".to_string(),
                            func: |args, _span| Ok(Value::Result(ResultValue::Err(Box::new(args[0].clone()))))
                        });
                    }

                    Err(RuntimeError::new(
                        "OPM2002",
                        format!("Use of undeclared identifier or symbol '{}'.", name),
                        *span,
                        "Verify that variable bindings have been declared in the active scope.".to_string(),
                    ))
                }
            }
            Expression::Binary { operator, left, right, span } => {
                let left_val = self.evaluate_expression(left)?;
                
                // Handle logical operators short-circuiting
                if operator == "and" {
                    if !self.is_truthy(&left_val) {
                        return Ok(Value::Bool(false));
                    }
                    let right_val = self.evaluate_expression(right)?;
                    return Ok(Value::Bool(self.is_truthy(&right_val)));
                } else if operator == "or" {
                    if self.is_truthy(&left_val) {
                        return Ok(Value::Bool(true));
                    }
                    let right_val = self.evaluate_expression(right)?;
                    return Ok(Value::Bool(self.is_truthy(&right_val)));
                }

                let right_val = self.evaluate_expression(right)?;

                match operator.as_str() {
                    "+" => self.eval_addition(left_val, right_val, *span),
                    "-" => self.eval_subtraction(left_val, right_val, *span),
                    "*" => self.eval_multiplication(left_val, right_val, *span),
                    "/" => self.eval_division(left_val, right_val, *span),
                    "%" => self.eval_modulo(left_val, right_val, *span),
                    "==" => Ok(Value::Bool(self.is_equal(&left_val, &right_val))),
                    "!=" => Ok(Value::Bool(!self.is_equal(&left_val, &right_val))),
                    "<" => self.eval_less(left_val, right_val, *span),
                    "<=" => self.eval_less_equal(left_val, right_val, *span),
                    ">" => self.eval_greater(left_val, right_val, *span),
                    ">=" => self.eval_greater_equal(left_val, right_val, *span),
                    _ => Err(RuntimeError::new(
                        "OPM1001",
                        format!("Unsupported binary operator '{}'.", operator),
                        *span,
                        "Contact CorePM compiler developers.".to_string(),
                    )),
                }
            }
            Expression::Unary { operator, operand, span } => {
                let operand_val = self.evaluate_expression(operand)?;
                match operator.as_str() {
                    "not" => Ok(Value::Bool(!self.is_truthy(&operand_val))),
                    "-" => match operand_val {
                        Value::Int(val) => Ok(Value::Int(-val)),
                        Value::Float(val) => Ok(Value::Float(-val)),
                        _ => Err(RuntimeError::new(
                            "OPM2004",
                            format!("Unary negation '-' is not supported on type '{}'.", operand_val.type_name()),
                            *span,
                            "Apply '-' operator on numeric Int or Float types only.".to_string(),
                        )),
                    },
                    _ => Err(RuntimeError::new(
                        "OPM1001",
                        format!("Unsupported unary operator '{}'.", operator),
                        *span,
                        "Contact compiler developers.".to_string(),
                    )),
                }
            }
            Expression::Array { elements, span } => {
                let mut vals = Vec::new();
                for el in elements {
                    vals.push(self.evaluate_expression(el)?);
                }
                Ok(Value::Array(vals))
            }
            Expression::Index { target, index, span } => {
                let target_val = self.evaluate_expression(target)?;
                let index_val = self.evaluate_expression(index)?;

                match (target_val, index_val) {
                    (Value::Array(arr), Value::Int(idx)) => {
                        let list_len = arr.len() as i64;
                        let real_idx = if idx < 0 { list_len + idx } else { idx };

                        if real_idx < 0 || real_idx >= list_len {
                            return Err(RuntimeError::new(
                                "OPM3003",
                                format!("Array index {} is out of bounds (length {}).", idx, list_len),
                                *span,
                                "Ensure indices map strictly between 0 and array length - 1.".to_string(),
                            ));
                        }
                        Ok(arr[real_idx as usize].clone())
                    }
                    (Value::String(s), Value::Int(idx)) => {
                        let chars: Vec<char> = s.chars().collect();
                        let len = chars.len() as i64;
                        let real_idx = if idx < 0 { len + idx } else { idx };

                        if real_idx < 0 || real_idx >= len {
                            return Err(RuntimeError::new(
                                "OPM3003",
                                format!("String index {} is out of bounds (length {}).", idx, len),
                                *span,
                                "Ensure index maps strictly inside string bounds.".to_string(),
                            ));
                        }
                        Ok(Value::Char(chars[real_idx as usize]))
                    }
                    (t, i) => Err(RuntimeError::new(
                        "OPM2004",
                        format!("Indexing is not supported between target '{}' and index '{}'.", t.type_name(), i.type_name()),
                        *span,
                        "Verify indexing bounds.".to_string(),
                    )),
                }
            }
            Expression::Call { callee, arguments, span } => {
                let callee_val = self.evaluate_expression(callee)?;
                
                let mut evaluated_args = Vec::new();
                for arg in arguments {
                    evaluated_args.push(self.evaluate_expression(&arg.value)?);
                }

                match callee_val {
                    Value::Function(func) => {
                        if func.parameters.len() != evaluated_args.len() {
                            return Err(RuntimeError::new(
                                "OPM3002",
                                format!("Function '{}' expects exactly {} parameters (found {}).", func.name, func.parameters.len(), evaluated_args.len()),
                                *span,
                                "Align call arguments count with function signature.".to_string(),
                            ));
                        }

                        let call_env = Rc::new(RefCell::new(Environment::with_parent(func.closure.clone())));
                        
                        // Bind arguments into function scope
                        for (param, arg_val) in func.parameters.iter().zip(evaluated_args) {
                            call_env.borrow_mut().define(param.name.clone(), arg_val, param.is_mutable);
                        }

                        let prev_env = self.environment.clone();
                        self.environment = call_env;

                        let mut ret_val = Value::None;
                        for stmt in &func.body {
                            let (_, flow) = self.evaluate_statement(stmt)?;
                            if let ControlFlow::Return(val) = flow {
                                ret_val = val;
                                break;
                            }
                        }

                        self.environment = prev_env;
                        Ok(ret_val)
                    }
                    Value::NativeFunction { name, func } => {
                        func(evaluated_args, *span)
                    }
                    _ => Err(RuntimeError::new(
                        "OPM2004",
                        format!("Type '{}' is not callable.", callee_val.type_name()),
                        *span,
                        "Ensure the target expression evaluates to a valid function.".to_string(),
                    )),
                }
            }
        }
    }

    // --- Statement Helper Blocks ---

    fn execute_block(&mut self, statements: &[Statement]) -> Result<(Value, ControlFlow), RuntimeError> {
        let block_env = Rc::new(RefCell::new(Environment::with_parent(self.environment.clone())));
        let prev_env = self.environment.clone();
        self.environment = block_env;

        let mut ret = (Value::None, ControlFlow::None);
        for stmt in statements {
            let res = self.evaluate_statement(stmt)?;
            if let ControlFlow::None = res.1 {
                continue;
            } else {
                ret = res;
                break;
            }
        }

        self.environment = prev_env;
        Ok(ret)
    }

    // --- Operator Calculation Helpers ---

    fn eval_addition(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Addition operator '+' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Ensure both operands evaluate to either numeric or string types.".to_string(),
            )),
        }
    }

    fn eval_subtraction(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Subtraction operator '-' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Verify both operands evaluate to Int or Float.".to_string(),
            )),
        }
    }

    fn eval_multiplication(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Multiplication operator '*' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Verify both operands evaluate to Int or Float.".to_string(),
            )),
        }
    }

    fn eval_division(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => {
                if b == 0 {
                    return Err(RuntimeError::new(
                        "OPM2004",
                        "Division by zero error.".to_string(),
                        span,
                        "Ensure the divisor does not evaluate to zero.".to_string(),
                    ));
                }
                Ok(Value::Int(a / b))
            }
            (Value::Float(a), Value::Float(b)) => {
                if b == 0.0 {
                    return Err(RuntimeError::new(
                        "OPM2004",
                        "Division by zero error.".to_string(),
                        span,
                        "Ensure the divisor does not evaluate to zero.".to_string(),
                    ));
                }
                Ok(Value::Float(a / b))
            }
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Division operator '/' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Verify both operands evaluate to Int or Float.".to_string(),
            )),
        }
    }

    fn eval_modulo(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => {
                if b == 0 {
                    return Err(RuntimeError::new(
                        "OPM2004",
                        "Modulo by zero error.".to_string(),
                        span,
                        "Ensure divisor does not evaluate to zero.".to_string(),
                    ));
                }
                Ok(Value::Int(a % b))
            }
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Modulo operator '%' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Verify both operands evaluate to Int.".to_string(),
            )),
        }
    }

    fn eval_less(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a < b)),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Less operator '<' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Compare only homogenous numeric types.".to_string(),
            )),
        }
    }

    fn eval_less_equal(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a <= b)),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Less-equal operator '<=' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Compare only homogenous numeric types.".to_string(),
            )),
        }
    }

    fn eval_greater(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a > b)),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Greater operator '>' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Compare only homogenous numeric types.".to_string(),
            )),
        }
    }

    fn eval_greater_equal(&self, l: Value, r: Value, span: Span) -> Result<Value, RuntimeError> {
        match (l, r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a >= b)),
            (a, b) => Err(RuntimeError::new(
                "OPM2004",
                format!("Greater-equal operator '>=' is not supported between types '{}' and '{}'.", a.type_name(), b.type_name()),
                span,
                "Compare only homogenous numeric types.".to_string(),
            )),
        }
    }

    fn is_truthy(&self, val: &Value) -> bool {
        match val {
            Value::None => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }

    fn is_equal(&self, l: &Value, r: &Value) -> bool {
        match (l, r) {
            (Value::None, Value::None) => true,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => {
                if a.len() != b.len() {
                    return false;
                }
                a.iter().zip(b.iter()).all(|(el_a, el_b)| self.is_equal(el_a, el_b))
            }
            _ => false,
        }
    }
}

use std::rc::Rc;
use std::cell::RefCell;
use crate::ast::{Parameter, Statement};
use crate::interpreter::environment::Environment;
use crate::interpreter::runtime_error::RuntimeError;
use crate::common::Span;

/// Enumerates all active runtime value categories inside the OriginPM execution frame.
#[derive(Clone)]
pub enum Value {
    None,
    Int(i64),
    Float(f64),
    String(String),
    Char(char),
    Bool(bool),
    Array(Vec<Value>),
    Option(OptionValue),
    Result(ResultValue),
    Function(FunctionValue),
    NativeFunction {
        name: String,
        func: fn(Vec<Value>, Span) -> Result<Value, RuntimeError>,
    },
}

#[derive(Debug, Clone)]
pub enum OptionValue {
    Some(Box<Value>),
    None,
}

#[derive(Debug, Clone)]
pub enum ResultValue {
    Ok(Box<Value>),
    Err(Box<Value>),
}

#[derive(Clone)]
pub struct FunctionValue {
    pub name: String,
    pub parameters: Vec<Parameter>,
    pub body: Vec<Statement>,
    pub closure: Rc<RefCell<Environment>>,
}

impl Value {
    /// Formats the value as a user-friendly display string.
    pub fn to_display_string(&self) -> String {
        match self {
            Self::None => "None".to_string(),
            Self::Int(val) => val.to_string(),
            Self::Float(val) => val.to_string(),
            Self::String(val) => val.clone(),
            Self::Char(val) => val.to_string(),
            Self::Bool(val) => if *val { "True".to_string() } else { "False".to_string() },
            Self::Array(elements) => {
                let items: Vec<String> = elements.iter().map(|e| e.to_display_string()).collect();
                format!("[{}]", items.join(", "))
            }
            Self::Option(OptionValue::Some(val)) => format!("Some({})", val.to_display_string()),
            Self::Option(OptionValue::None) => "None".to_string(),
            Self::Result(ResultValue::Ok(val)) => format!("Ok({})", val.to_display_string()),
            Self::Result(ResultValue::Err(val)) => format!("Err({})", val.to_display_string()),
            Self::Function(func) => format!("<function {}>", func.name),
            Self::NativeFunction { name, .. } => format!("<native function {}>", name),
        }
    }

    /// Returns a short technical name for type diagnostics.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Int(_) => "Int",
            Self::Float(_) => "Float",
            Self::String(_) => "String",
            Self::Char(_) => "Char",
            Self::Bool(_) => "Bool",
            Self::Array(_) => "Array",
            Self::Option(_) => "Option",
            Self::Result(_) => "Result",
            Self::Function(_) => "Function",
            Self::NativeFunction { .. } => "NativeFunction",
        }
    }
}

impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_display_string())
    }
}

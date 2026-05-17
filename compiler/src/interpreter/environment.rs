use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use crate::interpreter::value::Value;
use crate::interpreter::runtime_error::RuntimeError;
use crate::common::Span;

/// Hierarchical stack frame scoping environment containing local variable bindings and mutability constraints.
#[derive(Clone)]
pub struct Environment {
    /// Binds variable name to its runtime Value and `let mut` mutability flag (true = mutable).
    pub bindings: HashMap<String, (Value, bool)>,
    /// Pointer linking back to the parent scope environment block.
    pub parent: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    /// Creates a root-level environment frame.
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
            parent: None,
        }
    }

    /// Creates a nested child environment frame.
    pub fn with_parent(parent: Rc<RefCell<Environment>>) -> Self {
        Self {
            bindings: HashMap::new(),
            parent: Some(parent),
        }
    }

    /// Defines a new variable in the active stack frame.
    pub fn define(&mut self, name: String, value: Value, is_mutable: bool) {
        self.bindings.insert(name, (value, is_mutable));
    }

    /// Recursively attempts to update an existing variable.
    pub fn assign(&mut self, name: &str, value: Value, span: Span) -> Result<(), RuntimeError> {
        if let Some((_, is_mutable)) = self.bindings.get(name) {
            if !*is_mutable {
                return Err(RuntimeError::new(
                    "OPM3001",
                    format!("Cannot assign to immutable local variable binding '{}'.", name),
                    span,
                    "Declare the variable using 'let mut' instead of 'let' to allow mutation.".to_string(),
                ));
            }
            self.bindings.insert(name.to_string(), (value, true));
            return Ok(());
        }

        // Search in parent scope
        if let Some(ref parent_env) = self.parent {
            return parent_env.borrow_mut().assign(name, value, span);
        }

        Err(RuntimeError::new(
            "OPM2002",
            format!("Use of undeclared variable binding '{}' in assignment.", name),
            span,
            "Declare the variable with 'let' before assigning a value.".to_string(),
        ))
    }

    /// Recursively looks up the value of an active variable.
    pub fn get(&self, name: &str) -> Option<Value> {
        if let Some((value, _)) = self.bindings.get(name) {
            return Some(value.clone());
        }

        if let Some(ref parent_env) = self.parent {
            return parent_env.borrow().get(name);
        }

        None
    }

    /// Gathers all active bindings in the current chain hierarchy (primarily for session diagnostic `:env` inspection).
    pub fn list_bindings(&self) -> Vec<(String, Value, bool)> {
        let mut list = Vec::new();
        
        // Add current scope bindings
        for (k, (v, m)) in &self.bindings {
            list.push((k.clone(), v.clone(), *m));
        }

        // Add parent scopes recursively
        if let Some(ref parent_env) = self.parent {
            let mut parent_list = parent_env.borrow().list_bindings();
            list.append(&mut parent_list);
        }

        list
    }
}

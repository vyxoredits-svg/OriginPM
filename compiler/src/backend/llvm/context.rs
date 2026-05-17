use std::collections::HashMap;

/// Manages SSA register allocations, labels, and local variable bindings during LLVM IR generation.
pub struct LlvmContext {
    next_register: usize,
    next_label: usize,
    /// Maps OriginPM variable names to active pointer registers (e.g., "%x.addr")
    variables: HashMap<String, (String, String)>, // (Name -> (RegisterName, TypeString))
    /// Tracks global constant strings for direct registers printing
    pub globals: Vec<(String, String)>,          // (GlobalVarName -> StringValue)
    next_global_idx: usize,
}

impl LlvmContext {
    pub fn new() -> Self {
        Self {
            next_register: 1,
            next_label: 1,
            variables: HashMap::new(),
            globals: Vec::new(),
            next_global_idx: 1,
        }
    }

    /// Allocates a fresh numerical SSA register identifier (e.g. "%5").
    pub fn next_reg(&mut self) -> String {
        let reg = format!("%{}", self.next_register);
        self.next_register += 1;
        reg
    }

    /// Allocates a fresh block label identifier (e.g. "label_2").
    pub fn next_label(&mut self) -> String {
        let label = format!("label_{}", self.next_label);
        self.next_label += 1;
        label
    }

    /// Declares a variable binding inside the active LLVM stack frame.
    pub fn bind_variable(&mut self, name: String, reg: String, ty_str: String) {
        self.variables.insert(name, (reg, ty_str));
    }

    /// Resolves the pointer register of a previously bound local variable.
    pub fn lookup_variable(&self, name: &str) -> Option<(String, String)> {
        self.variables.get(name).cloned()
    }

    /// Wipes all local variables to prevent namespace bleeding across function boundaries.
    pub fn clear_local_variables(&mut self) {
        self.variables.clear();
        self.next_register = 1;
    }

    /// Registers a string literal as a global constant array and returns its pointer.
    pub fn register_global_string(&mut self, val: String) -> String {
        let name = format!("@.str.{}", self.next_global_idx);
        self.next_global_idx += 1;
        self.globals.push((name.clone(), val));
        name
    }
}

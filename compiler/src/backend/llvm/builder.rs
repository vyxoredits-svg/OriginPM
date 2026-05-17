/// Emits standard, beautifully formatted textual LLVM SSA instructions.
pub struct LlvmBuilder {
    pub code: String,
}

impl LlvmBuilder {
    pub fn new() -> Self {
        Self { code: String::new() }
    }

    /// Emits a single indentation line of LLVM assembly.
    pub fn emit(&mut self, line: &str) {
        self.code.push_str(&format!("  {}\n", line));
    }

    /// Appends a raw root-level line (like label markers).
    pub fn emit_raw(&mut self, line: &str) {
        self.code.push_str(&format!("{}\n", line));
    }

    /// Allocates local stack frame memory.
    pub fn alloca(&mut self, reg: &str, ty: &str) {
        self.emit(&format!("{} = alloca {}", reg, ty));
    }

    /// Stores a register/constant into a stack pointer.
    pub fn store(&mut self, src: &str, dest: &str, ty: &str) {
        self.emit(&format!("store {} {}, ptr {}", ty, src, dest));
    }

    /// Loads a register from a stack pointer.
    pub fn load(&mut self, target: &str, src: &str, ty: &str) {
        self.emit(&format!("{} = load {}, ptr {}", target, ty, src));
    }

    /// Emits integer addition.
    pub fn add(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = add {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits integer subtraction.
    pub fn sub(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = sub {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits integer multiplication.
    pub fn mul(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = mul {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits integer signed division.
    pub fn sdiv(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = sdiv {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits float double addition.
    pub fn fadd(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = fadd {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits float double subtraction.
    pub fn fsub(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = fsub {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits float double multiplication.
    pub fn fmul(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = fmul {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits float double division.
    pub fn fdiv(&mut self, target: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = fdiv {} {}, {}", target, ty, lhs, rhs));
    }

    /// Emits integer comparisons (eq, ne, slt, sle, sgt, sge).
    pub fn icmp(&mut self, target: &str, cond: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = icmp {} {} {}, {}", target, cond, ty, lhs, rhs));
    }

    /// Emits float comparisons (oeq, one, olt, ole, ogt, oge).
    pub fn fcmp(&mut self, target: &str, cond: &str, lhs: &str, rhs: &str, ty: &str) {
        self.emit(&format!("{} = fcmp {} {} {}, {}", target, cond, ty, lhs, rhs));
    }

    /// Emits standard unconditional branch jumps.
    pub fn br(&mut self, label: &str) {
        self.emit(&format!("br label %{}", label));
    }

    /// Emits conditional branch jumps.
    pub fn cond_br(&mut self, cond: &str, true_label: &str, false_label: &str) {
        self.emit(&format!("br i1 {}, label %{}, label %{}", cond, true_label, false_label));
    }

    /// Emits labels block markers.
    pub fn emit_label(&mut self, label: &str) {
        self.emit_raw(&format!("{}:", label));
    }

    /// Emits returns function flow.
    pub fn ret(&mut self, val: Option<&str>, ty: &str) {
        match val {
            Some(v) => self.emit(&format!("ret {} {}", ty, v)),
            None => self.emit("ret void"),
        }
    }

    /// Emits function calls.
    pub fn call(&mut self, target: Option<&str>, ret_ty: &str, func_name: &str, args: &[(String, String)]) {
        let formatted_args: Vec<String> = args
            .iter()
            .map(|(ty, val)| format!("{} {}", ty, val))
            .collect();
        
        let args_str = formatted_args.join(", ");
        
        match target {
            Some(t) => self.emit(&format!("{} = call {} @{}({})", t, ret_ty, func_name, args_str)),
            None => self.emit(&format!("call void @{}({})", func_name, args_str)),
        }
    }
}

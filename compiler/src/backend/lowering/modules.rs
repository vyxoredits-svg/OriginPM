use crate::ast::SourceFile;
use crate::backend::llvm::{LlvmContext, LlvmTarget};
use crate::backend::lowering::functions::lower_function;

/// Lowers a full OriginPM module to a single compilable LLVM IR assembly string.
pub fn lower_module(file: &SourceFile) -> Result<String, String> {
    let mut context = LlvmContext::new();
    let mut code_body = String::new();

    // 1. Gather all functions
    for decl in &file.declarations {
        match decl {
            crate::ast::Declaration::Function(ref func_decl) => {
                let fn_ir = lower_function(func_decl, &mut crate::backend::llvm::LlvmBuilder::new(), &mut context)?;
                code_body.push_str(&fn_ir);
            }
            _ => {}
        }
    }

    // 2. Prepend standard headers and globals allocations
    let mut full_assembly = String::new();
    full_assembly.push_str(&LlvmTarget::get_layout_header());
    full_assembly.push_str("\n; --- Global Strings ---\n");

    for (glob_name, val) in &context.globals {
        // Format string constant byte array with null terminator
        let escaped = val.replace("\"", "\\22").replace("\n", "\\0A") + "\\00";
        let len = val.len() + 1; // Count characters plus null terminator
        
        full_assembly.push_str(&format!(
            "{} = private unnamed_addr constant [{} x i8] c\"{}\", align 1\n",
            glob_name, len, escaped
        ));
    }

    // 3. Declare standard built-in bindings
    full_assembly.push_str("\n; --- Core Std Declarations ---\n");
    full_assembly.push_str("declare void @printLine(ptr)\n");
    full_assembly.push_str("declare void @print(ptr)\n\n");

    full_assembly.push_str("; --- Compiled Custom Functions ---\n");
    full_assembly.push_str(&code_body);

    Ok(full_assembly)
}

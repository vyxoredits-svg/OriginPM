pub mod llvm;
pub mod lowering;
pub mod linker;
pub mod diagnostics;

use std::fs;
use crate::ast::SourceFile;
use crate::backend::lowering::lower_module;
use crate::backend::linker::link_executable;

/// High-level compiler runner lowering AST nodes to target LLVM IR and linking to a native binary.
pub fn compile_to_native(
    file: &SourceFile,
    ir_out_path: &str,
    bin_out_path: &str,
) -> Result<(), String> {
    // 1. Lower modules AST to textual LLVM IR assembly
    let ir_assembly = lower_module(file)?;

    // 2. Write textual IR assembly code to disk (.ll file)
    fs::write(ir_out_path, ir_assembly)
        .map_err(|err| format!("Failed to write generated LLVM IR to file '{}': {}", ir_out_path, err))?;

    // 3. Link IR assembly into native binary via system clang compiler
    link_executable(ir_out_path, bin_out_path)?;

    Ok(())
}

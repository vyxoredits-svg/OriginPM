use crate::ast::FunctionDeclaration;
use crate::backend::llvm::{LlvmContext, LlvmBuilder, LlvmType};
use crate::backend::lowering::statements::lower_statement;
use crate::backend::lowering::control_flow::lower_control_flow;

/// Lowers custom function definitions to LLVM function blocks.
pub fn lower_function(
    func: &FunctionDeclaration,
    builder: &mut LlvmBuilder,
    context: &mut LlvmContext,
) -> Result<String, String> {
    // 1. Reset local variables scope and registers counters
    context.clear_local_variables();

    // 2. Map return type
    let ret_ty = match &func.return_type {
        Some(sig) => LlvmType::from_signature(sig),
        None => LlvmType::Void,
    };

    // 3. Map parameters list
    let mut param_signatures = Vec::new();
    let mut store_instructions = Vec::new();

    for param in &func.parameters {
        let ty = LlvmType::from_signature(&param.signature);
        let ty_str = ty.to_string();
        let param_reg = format!("%{}", param.name);
        
        param_signatures.push(format!("{} {}", ty_str, param_reg));
        
        // Parameter alloca store maps to support mutations
        let ptr_reg = format!("%{}.addr", param.name);
        store_instructions.push((param.name.clone(), param_reg, ptr_reg, ty_str));
    }

    let params_str = param_signatures.join(", ");
    let mut fn_code = LlvmBuilder::new();

    // 4. Emit function signature header
    fn_code.emit_raw(&format!("define {} @{}({}) {{", ret_ty.to_string(), func.name, params_str));

    // 5. Store parameters in local variables
    for (name, val_reg, ptr_reg, ty_str) in store_instructions {
        fn_code.alloca(&ptr_reg, &ty_str);
        fn_code.store(&val_reg, &ptr_reg, &ty_str);
        context.bind_variable(name, ptr_reg, ty_str);
    }

    // 6. Lower statements inside body
    let mut has_ret = false;
    for stmt in &func.body {
        match stmt {
            crate::ast::Statement::If(_) | crate::ast::Statement::While(_) => {
                lower_control_flow(stmt, &mut fn_code, context)?;
            }
            crate::ast::Statement::Return { .. } => {
                lower_statement(stmt, &mut fn_code, context)?;
                has_ret = true;
            }
            _ => {
                lower_statement(stmt, &mut fn_code, context)?;
            }
        }
    }

    // 7. Enforce clean block return default
    if !has_ret {
        match ret_ty {
            LlvmType::Void => fn_code.ret(None, "void"),
            LlvmType::I64 => fn_code.ret(Some("0"), "i64"),
            LlvmType::Double => fn_code.ret(Some("0.0"), "double"),
            LlvmType::I1 => fn_code.ret(Some("0"), "i1"),
            _ => fn_code.ret(None, "void"),
        }
    }

    fn_code.emit_raw("}\n");
    Ok(fn_code.code)
}

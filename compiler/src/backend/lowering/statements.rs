use crate::ast::Statement;
use crate::backend::llvm::{LlvmContext, LlvmBuilder, LlvmType};
use crate::backend::lowering::expressions::lower_expression;

/// Lowers standard AST statements (bindings, assignments, and returns) to LLVM IR.
pub fn lower_statement(
    stmt: &Statement,
    builder: &mut LlvmBuilder,
    context: &mut LlvmContext,
) -> Result<(), String> {
    match stmt {
        Statement::LetBinding(ref binding) => {
            let (init_val, init_ty) = lower_expression(&binding.initializer, builder, context)?;
            
            let ty_str = init_ty.to_string();
            let ptr_reg = format!("%{}.addr", binding.name);

            // Allocate local frame memory and store initializer
            builder.alloca(&ptr_reg, &ty_str);
            builder.store(&init_val, &ptr_reg, &ty_str);

            // Register variable in context map
            context.bind_variable(binding.name.clone(), ptr_reg, ty_str);
            Ok(())
        }
        Statement::Assignment { ref target, ref value, .. } => {
            let var_name = match target {
                crate::ast::Expression::Identifier { name, .. } => name.clone(),
                _ => return Err("Invalid assignment target in LLVM lowering.".to_string()),
            };

            let (val, ty) = lower_expression(value, builder, context)?;
            let ty_str = ty.to_string();

            if let Some((ptr_reg, bound_ty)) = context.lookup_variable(&var_name) {
                if bound_ty != &ty_str {
                    return Err(format!("Type mismatch in variable assignment to '{}' (expected {}, found {}).", var_name, bound_ty, ty_str));
                }
                builder.store(&val, ptr_reg, &ty_str);
                Ok(())
            } else {
                Err(format!("Undeclared variable '{}' in assignment during backend lowering.", var_name))
            }
        }
        Statement::Return { ref value, .. } => {
            match value {
                Some(expr) => {
                    let (val, ty) = lower_expression(expr, builder, context)?;
                    builder.ret(Some(&val), &ty.to_string());
                }
                None => {
                    builder.ret(None, "void");
                }
            }
            Ok(())
        }
        Statement::Expression(ref expr) => {
            let _ = lower_expression(expr, builder, context)?;
            Ok(())
        }
        _ => Err("Statement type not yet supported in basic native LLVM lowering.".to_string()),
    }
}

use crate::ast::Statement;
use crate::backend::llvm::{LlvmContext, LlvmBuilder, LlvmType};
use crate::backend::lowering::expressions::lower_expression;
use crate::backend::lowering::statements::lower_statement;

/// Lowers conditional if/else blocks and loops to branch-jump SSA labels.
pub fn lower_control_flow(
    stmt: &Statement,
    builder: &mut LlvmBuilder,
    context: &mut LlvmContext,
) -> Result<(), String> {
    match stmt {
        Statement::If(ref if_stmt) => {
            // Allocate labels for standard SSA flow
            let then_label = context.next_label();
            let else_label = context.next_label();
            let merge_label = context.next_label();

            // 1. Evaluate Condition
            let (cond_val, cond_ty) = lower_expression(&if_stmt.condition, builder, context)?;
            if cond_ty != LlvmType::I1 {
                return Err("If statement condition must evaluate to a boolean type.".to_string());
            }

            builder.cond_br(&cond_val, &then_label, &else_label);

            // 2. Then Branch
            builder.emit_label(&then_label);
            for s in &if_stmt.then_branch {
                lower_statement(s, builder, context)?;
            }
            builder.br(&merge_label);

            // 3. Else Branch
            builder.emit_label(&else_label);
            if let Some(ref else_branch) = if_stmt.else_branch {
                for s in else_branch {
                    lower_statement(s, builder, context)?;
                }
            }
            builder.br(&merge_label);

            // 4. Merge Junction
            builder.emit_label(&merge_label);
            Ok(())
        }
        Statement::While(ref while_stmt) => {
            let cond_label = context.next_label();
            let body_label = context.next_label();
            let end_label = context.next_label();

            builder.br(&cond_label);

            // 1. Loop Condition Block
            builder.emit_label(&cond_label);
            let (cond_val, cond_ty) = lower_expression(&while_stmt.condition, builder, context)?;
            if cond_ty != LlvmType::I1 {
                return Err("While loop condition must evaluate to a boolean type.".to_string());
            }
            builder.cond_br(&cond_val, &body_label, &end_label);

            // 2. Loop Body Block
            builder.emit_label(&body_label);
            for s in &while_stmt.body {
                // Support nested statement routing
                match s {
                    Statement::If(_) | Statement::While(_) => {
                        lower_control_flow(s, builder, context)?;
                    }
                    _ => {
                        lower_statement(s, builder, context)?;
                    }
                }
            }
            builder.br(&cond_label);

            // 3. Loop End
            builder.emit_label(&end_label);
            Ok(())
        }
        _ => Err("Invalid control-flow statement routed to lowering.".to_string()),
    }
}

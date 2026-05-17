use crate::ast::{Expression, Literal};
use crate::backend::llvm::{LlvmContext, LlvmBuilder, LlvmType};

/// Lowers an AST expression into textual LLVM IR SSA instructions.
///
/// # Returns
/// - `Ok((register_or_constant, llvm_type))`
pub fn lower_expression(
    expr: &Expression,
    builder: &mut LlvmBuilder,
    context: &mut LlvmContext,
) -> Result<(String, LlvmType), String> {
    match expr {
        Expression::Literal { ref value, .. } => match value {
            Literal::Int(val) => Ok((val.to_string(), LlvmType::I64)),
            Literal::Float(val) => {
                let parsed = val.parse::<f64>().unwrap_or(0.0);
                Ok((parsed.to_string(), LlvmType::Double))
            }
            Literal::Bool(val) => {
                let bit = if *val { "1" } else { "0" };
                Ok((bit.to_string(), LlvmType::I1))
            }
            Literal::Char(val) => {
                let ascii = *val as u8;
                Ok((ascii.to_string(), LlvmType::I8))
            }
            Literal::String(val) => {
                let glob_ptr = context.register_global_string(val.clone());
                Ok((glob_ptr, LlvmType::Ptr))
            }
        }
        Expression::Identifier { ref name, .. } => {
            if let Some((pointer_reg, ty_str)) = context.lookup_variable(name) {
                let load_reg = context.next_reg();
                builder.load(&load_reg, &pointer_reg, &ty_str);
                
                // Parse target type from string
                let ty = match ty_str.as_str() {
                    "i64" => LlvmType::I64,
                    "double" => LlvmType::Double,
                    "i1" => LlvmType::I1,
                    "i8" => LlvmType::I8,
                    _ => LlvmType::Ptr,
                };
                
                Ok((load_reg, ty))
            } else {
                Err(format!("Undeclared identifier '{}' during backend lowering.", name))
            }
        }
        Expression::Binary { ref operator, ref left, ref right, .. } => {
            let (l_val, l_ty) = lower_expression(left, builder, context)?;
            let (r_val, r_ty) = lower_expression(right, builder, context)?;

            if l_ty != r_ty {
                return Err(format!("Binary operations require matching types (found {:?} and {:?}).", l_ty, r_ty));
            }

            let target_reg = context.next_reg();
            let ty_str = l_ty.to_string();

            match l_ty {
                LlvmType::I64 | LlvmType::I32 => {
                    match operator.as_str() {
                        "+" => builder.add(&target_reg, &l_val, &r_val, &ty_str),
                        "-" => builder.sub(&target_reg, &l_val, &r_val, &ty_str),
                        "*" => builder.mul(&target_reg, &l_val, &r_val, &ty_str),
                        "/" => builder.sdiv(&target_reg, &l_val, &r_val, &ty_str),
                        "==" => {
                            builder.icmp(&target_reg, "eq", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        "!=" => {
                            builder.icmp(&target_reg, "ne", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        "<" => {
                            builder.icmp(&target_reg, "slt", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        "<=" => {
                            builder.icmp(&target_reg, "sle", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        ">" => {
                            builder.icmp(&target_reg, "sgt", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        ">=" => {
                            builder.icmp(&target_reg, "sge", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        _ => return Err(format!("Unsupported binary operator '{}' for integers.", operator)),
                    }
                    Ok((target_reg, LlvmType::I64))
                }
                LlvmType::Double => {
                    match operator.as_str() {
                        "+" => builder.fadd(&target_reg, &l_val, &r_val, &ty_str),
                        "-" => builder.fsub(&target_reg, &l_val, &r_val, &ty_str),
                        "*" => builder.fmul(&target_reg, &l_val, &r_val, &ty_str),
                        "/" => builder.fdiv(&target_reg, &l_val, &r_val, &ty_str),
                        "==" => {
                            builder.fcmp(&target_reg, "oeq", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        "!=" => {
                            builder.fcmp(&target_reg, "one", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        "<" => {
                            builder.fcmp(&target_reg, "olt", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        "<=" => {
                            builder.fcmp(&target_reg, "ole", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        ">" => {
                            builder.fcmp(&target_reg, "ogt", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        ">=" => {
                            builder.fcmp(&target_reg, "oge", &l_val, &r_val, &ty_str);
                            return Ok((target_reg, LlvmType::I1));
                        }
                        _ => return Err(format!("Unsupported binary operator '{}' for floats.", operator)),
                    }
                    Ok((target_reg, LlvmType::Double))
                }
                LlvmType::I1 => {
                    match operator.as_str() {
                        "and" => builder.mul(&target_reg, &l_val, &r_val, &ty_str), // boolean multiplication is logical AND
                        "or" => builder.add(&target_reg, &l_val, &r_val, &ty_str),  // boolean addition is logical OR
                        _ => return Err(format!("Unsupported logical operator '{}'.", operator)),
                    }
                    Ok((target_reg, LlvmType::I1))
                }
                _ => Err("Invalid operand types in binary evaluation.".to_string()),
            }
        }
        Expression::Call { ref callee, ref arguments, .. } => {
            let func_name = match &**callee {
                Expression::Identifier { name, .. } => name.clone(),
                _ => return Err("Indirect function calling is not supported in native LLVM codegen.".to_string()),
            };

            let mut lowered_args = Vec::new();
            for arg in arguments {
                let (val, ty) = lower_expression(&arg.value, builder, context)?;
                lowered_args.push((ty.to_string(), val));
            }

            // Assume i64 return type if function is not standard print
            let ret_ty = if func_name == "printLine" {
                LlvmType::Void
            } else {
                LlvmType::I64
            };

            if ret_ty == LlvmType::Void {
                builder.call(None, "void", &func_name, &lowered_args);
                Ok(("".to_string(), LlvmType::Void))
            } else {
                let call_reg = context.next_reg();
                builder.call(Some(&call_reg), &ret_ty.to_string(), &func_name, &lowered_args);
                Ok((call_reg, ret_ty))
            }
        }
        _ => Err("Expression type not yet supported in basic native LLVM lowering.".to_string()),
    }
}

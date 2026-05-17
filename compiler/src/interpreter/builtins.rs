use std::time::{SystemTime, UNIX_EPOCH};
use crate::interpreter::value::Value;
use crate::interpreter::environment::Environment;
use crate::interpreter::runtime_error::RuntimeError;
use crate::common::Span;

/// Registers all native core functions directly into the starting environment frame.
pub fn register_builtins(env: &mut Environment) {
    // 1. printLine(...)
    env.define(
        "printLine".to_string(),
        Value::NativeFunction {
            name: "printLine".to_string(),
            func: builtin_print_line,
        },
        false,
    );

    // 2. string(...)
    env.define(
        "string".to_string(),
        Value::NativeFunction {
            name: "string".to_string(),
            func: builtin_string,
        },
        false,
    );

    // 3. int(...)
    env.define(
        "int".to_string(),
        Value::NativeFunction {
            name: "int".to_string(),
            func: builtin_int,
        },
        false,
    );

    // 4. float(...)
    env.define(
        "float".to_string(),
        Value::NativeFunction {
            name: "float".to_string(),
            func: builtin_float,
        },
        false,
    );

    // 5. len(...)
    env.define(
        "len".to_string(),
        Value::NativeFunction {
            name: "len".to_string(),
            func: builtin_len,
        },
        false,
    );

    // 6. clock()
    env.define(
        "clock".to_string(),
        Value::NativeFunction {
            name: "clock".to_string(),
            func: builtin_clock,
        },
        false,
    );
}

fn builtin_print_line(args: Vec<Value>, _span: Span) -> Result<Value, RuntimeError> {
    let output: Vec<String> = args.iter().map(|a| a.to_display_string()).collect();
    println!("{}", output.join(" "));
    Ok(Value::None)
}

fn builtin_string(args: Vec<Value>, span: Span) -> Result<Value, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::new(
            "OPM3002",
            "Function 'string()' expects at least 1 parameter.".to_string(),
            span,
            "Provide the argument value to cast to string.".to_string(),
        ));
    }
    Ok(Value::String(args[0].to_display_string()))
}

fn builtin_int(args: Vec<Value>, span: Span) -> Result<Value, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::new(
            "OPM3002",
            "Function 'int()' expects at least 1 parameter.".to_string(),
            span,
            "Provide the argument value to cast to int.".to_string(),
        ));
    }

    match &args[0] {
        Value::Int(val) => Ok(Value::Int(*val)),
        Value::Float(val) => Ok(Value::Int(*val as i64)),
        Value::String(s) => match s.trim().parse::<i64>() {
            Ok(val) => Ok(Value::Int(val)),
            Err(_) => Err(RuntimeError::new(
                "OPM2004",
                format!("Failed to parse string '{}' as an integer.", s),
                span,
                "Ensure the string contains only numeric digits.".to_string(),
            )),
        },
        Value::Bool(b) => Ok(Value::Int(if *b { 1 } else { 0 })),
        _ => Err(RuntimeError::new(
            "OPM2004",
            format!("Cannot cast type '{}' to an integer.", args[0].type_name()),
            span,
            "Use int() on Int, Float, String, or Bool types only.".to_string(),
        )),
    }
}

fn builtin_float(args: Vec<Value>, span: Span) -> Result<Value, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::new(
            "OPM3002",
            "Function 'float()' expects at least 1 parameter.".to_string(),
            span,
            "Provide the argument value to cast to float.".to_string(),
        ));
    }

    match &args[0] {
        Value::Float(val) => Ok(Value::Float(*val)),
        Value::Int(val) => Ok(Value::Float(*val as f64)),
        Value::String(s) => match s.trim().parse::<f64>() {
            Ok(val) => Ok(Value::Float(val)),
            Err(_) => Err(RuntimeError::new(
                "OPM2004",
                format!("Failed to parse string '{}' as a float.", s),
                span,
                "Ensure the string represents a valid decimal number.".to_string(),
            )),
        },
        _ => Err(RuntimeError::new(
            "OPM2004",
            format!("Cannot cast type '{}' to float.", args[0].type_name()),
            span,
            "Use float() on Float, Int, or String types only.".to_string(),
        )),
    }
}

fn builtin_len(args: Vec<Value>, span: Span) -> Result<Value, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::new(
            "OPM3002",
            "Function 'len()' expects at least 1 parameter.".to_string(),
            span,
            "Provide an array list or string value to query length.".to_string(),
        ));
    }

    match &args[0] {
        Value::String(s) => Ok(Value::Int(s.chars().count() as i64)),
        Value::Array(arr) => Ok(Value::Int(arr.len() as i64)),
        _ => Err(RuntimeError::new(
            "OPM2004",
            format!("Function 'len()' is not supported on type '{}'.", args[0].type_name()),
            span,
            "Use len() on String or Array types only.".to_string(),
        )),
    }
}

fn builtin_clock(_args: Vec<Value>, _span: Span) -> Result<Value, RuntimeError> {
    let start = SystemTime::now();
    let since_the_epoch = start
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Ok(Value::Float(since_the_epoch.as_secs_f64()))
}

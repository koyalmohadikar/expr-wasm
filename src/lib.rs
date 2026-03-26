use evalexpr::*;
use wasm_bindgen::prelude::*;

// ---------------------------------------------
// JS -> Rust Expression Converter
// ---------------------------------------------
fn convert_js_expression(expr: &str) -> String {
    expr.replace("Math.min", "min")
        .replace("Math.max", "max")
        .replace("Math.abs", "abs")
}

// ---------------------------------------------
// Helper for argument count error
// ---------------------------------------------
fn arg_error(expected: usize, actual: usize) -> EvalexprError {
    EvalexprError::WrongOperatorArgumentAmount { expected, actual }
}

// ---------------------------------------------
// Math functions for evaluator
// ---------------------------------------------
fn build_context() -> HashMapContext {
    let mut ctx = HashMapContext::new();

    // ---------------- MIN ----------------
    ctx.set_function(
        "min".into(),
        Function::new(|value| {
            let args = value.as_tuple()?;
            if args.len() != 2 {
                return Err(arg_error(2, args.len()));
            }
            let a = args[0].as_number()?;
            let b = args[1].as_number()?;
            Ok(Value::from(a.min(b)))
        }),
    )
    .unwrap();

    // ---------------- MAX ----------------
    ctx.set_function(
        "max".into(),
        Function::new(|value| {
            let args = value.as_tuple()?;
            if args.len() != 2 {
                return Err(arg_error(2, args.len()));
            }
            let a = args[0].as_number()?;
            let b = args[1].as_number()?;
            Ok(Value::from(a.max(b)))
        }),
    )
    .unwrap();

    // ---------------- ABS ----------------
    ctx.set_function(
        "abs".into(),
        Function::new(|value| {
            // Unary: sometimes a tuple, sometimes a direct value
            let num = match value {
                Value::Tuple(t) => {
                    if t.len() != 1 {
                        return Err(arg_error(1, t.len()));
                    }
                    t[0].as_number()?
                }
                _ => value.as_number()?, // direct Int(-9) or Float(..)
            };

            Ok(Value::from(num.abs()))
        }),
    )
    .unwrap();

    ctx
}

// ---------------------------------------------
// Main exposed WASM function
// ---------------------------------------------

fn handle_includes_expr(expr: &str) -> Option<String> {
    // Match: !["RA"].includes("RA")
    if expr.contains(".includes(") {
        // extract array content
        let array_start = expr.find('[')?;
        let array_end = expr.find(']')?;
        let value_start = expr.find('(')? + 1;
        let value_end = expr.rfind(')')?;

        let array_content = &expr[array_start + 1..array_end];
        let value = &expr[value_start..value_end];

        // clean quotes
        let array_items: Vec<&str> = array_content
            .split(',')
            .map(|s| s.trim().trim_matches('"'))
            .collect();

        let search = value.trim().trim_matches('"');

        let includes = array_items.contains(&search);

        let result = if expr.trim_start().starts_with('!') {
            !includes
        } else {
            includes
        };

        return Some(if result { "1" } else { "0" }.to_string());
    }

    None
}

#[wasm_bindgen]
pub fn eval_expression(expr: &str) -> String {
    if let Some(result) = handle_includes_expr(expr) {
        return result;
    }

    let converted = convert_js_expression(expr);
    let ctx = build_context();

    match eval_with_context(&converted, &ctx) {
        Ok(value) => value.to_string(),
        Err(err) => format!("Error: {}", err),
    }
}

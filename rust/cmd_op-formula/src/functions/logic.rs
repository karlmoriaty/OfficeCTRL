// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Logical aggregation functions. The conditional forms (IF/IFS/SWITCH/IFERROR)
// are short-circuiting and therefore live in the evaluator, not here.

use super::{check_arity, truth, Arg};
use crate::error::SpError;
use crate::value::Value;

/// Gather logical operands: text/bools are coerced when passed directly, but
/// only booleans and numbers count when they arrive through a range, and
/// blanks never count at all. Per Excel, a call with no logical values is
/// #VALUE! rather than TRUE/FALSE.
fn logical_operands(args: &[Arg]) -> Result<Vec<bool>, SpError> {
    let mut out = Vec::new();
    for a in args {
        if a.from_ref {
            for v in a.eval.flatten() {
                match v {
                    Value::Number(n) => out.push(n != 0.0),
                    Value::Bool(b) => out.push(b),
                    Value::Error(e) => return Err(e),
                    _ => {}
                }
            }
        } else {
            match a.scalar()? {
                Value::Blank => {}
                Value::Error(e) => return Err(e),
                v => out.push(v.to_bool()?),
            }
        }
    }
    if out.is_empty() {
        return Err(SpError::value());
    }
    Ok(out)
}

pub fn call(name: &str, args: &[Arg]) -> Option<Result<Value, SpError>> {
    Some(match name {
        "AND" => (|| {
            let vals = logical_operands(args)?;
            Ok(Value::Bool(vals.iter().all(|b| *b)))
        })(),
        "OR" => (|| {
            let vals = logical_operands(args)?;
            Ok(Value::Bool(vals.iter().any(|b| *b)))
        })(),
        "XOR" => (|| {
            let vals = logical_operands(args)?;
            Ok(Value::Bool(vals.iter().filter(|b| **b).count() % 2 == 1))
        })(),
        "NOT" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(!truth(&args[0])?))
        })(),
        "TRUE" => (|| {
            check_arity(args, 0, 0)?;
            Ok(Value::Bool(true))
        })(),
        "FALSE" => (|| {
            check_arity(args, 0, 0)?;
            Ok(Value::Bool(false))
        })(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Matrix};

    fn a(v: Value) -> Arg {
        Arg {
            eval: Eval::Value(v),
            origin: None,
            from_ref: false,
        }
    }

    fn rng(vals: Vec<Value>) -> Arg {
        let n = vals.len();
        Arg {
            eval: Eval::Matrix(Matrix::new(n, 1, vals)),
            origin: None,
            from_ref: true,
        }
    }

    fn v(name: &str, args: &[Arg]) -> Result<Value, SpError> {
        call(name, args).expect("known")
    }

    #[test]
    fn and_or_xor_truth_tables() {
        assert_eq!(
            v("AND", &[a(Value::Bool(true)), a(Value::Bool(true))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("AND", &[a(Value::Bool(true)), a(Value::Number(0.0))]).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            v("OR", &[a(Value::Bool(false)), a(Value::Number(2.0))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("XOR", &[a(Value::Bool(true)), a(Value::Bool(true))]).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            v("XOR", &[a(Value::Bool(true)), a(Value::Bool(false))]).unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn text_through_a_range_is_ignored_but_direct_text_coerces() {
        let range = rng(vec![
            Value::text("hello"),
            Value::Bool(true),
            Value::Number(1.0),
        ]);
        assert_eq!(v("AND", &[range]).unwrap(), Value::Bool(true));
        assert_eq!(
            v("AND", &[a(Value::text("TRUE"))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("AND", &[a(Value::text("nope"))]).unwrap_err(),
            SpError::value()
        );
    }

    #[test]
    fn no_logical_values_is_an_error() {
        assert_eq!(
            v("AND", &[rng(vec![Value::text("x"), Value::Blank])]).unwrap_err(),
            SpError::value()
        );
        assert_eq!(v("OR", &[]).unwrap_err(), SpError::value());
    }

    #[test]
    fn errors_propagate() {
        let args = [a(Value::Error(SpError::div0())), a(Value::Bool(true))];
        assert_eq!(v("AND", &args).unwrap_err(), SpError::div0());
    }

    #[test]
    fn not_true_false() {
        assert_eq!(
            v("NOT", &[a(Value::Bool(false))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("NOT", &[a(Value::Number(0.0))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(v("TRUE", &[]).unwrap(), Value::Bool(true));
        assert_eq!(v("FALSE", &[]).unwrap(), Value::Bool(false));
    }
}

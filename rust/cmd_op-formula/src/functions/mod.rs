// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Function registry and the argument-coercion helpers every function shares.
//
// The helpers encode two Excel rules that re-implementations frequently miss:
//
//   1. Values that reach an aggregate *through a range* are filtered by type
//      (SUM ignores text in A1:A5).
//   2. The same values passed *directly* are coerced (SUM("3") is 3, and
//      SUM("x") is #VALUE!).
//
// Keeping both behaviours in `numbers_propagating` means individual functions
// never have to think about it.

pub mod date;
pub mod info;
pub mod logic;
pub mod lookup;
pub mod math;
pub mod stats;
pub mod text;

use crate::error::SpError;
use crate::value::{Eval, Matrix, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellPos {
    pub row: u32,
    pub col: u32,
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub eval: Eval,
    pub origin: Option<CellPos>,
    pub from_ref: bool,
}

impl Arg {
    pub fn scalar(&self) -> Result<Value, SpError> {
        self.eval.clone().scalarize()
    }

    pub fn matrix(&self) -> Matrix {
        match &self.eval {
            Eval::Value(v) => Matrix::single(v.clone()),
            Eval::Matrix(m) => m.clone(),
        }
    }
}

pub struct Ctx<'a> {
    pub default_sheet: Option<&'a str>,
}

/// Dispatch a function by upper-case name. `None` means "no such function" and
/// the evaluator turns that into #NAME?.
pub fn call(name: &str, args: &[Arg], ctx: &Ctx<'_>) -> Option<Result<Value, SpError>> {
    if let Some(r) = math::call(name, args) {
        return Some(r);
    }
    if let Some(r) = stats::call(name, args) {
        return Some(r);
    }
    if let Some(r) = logic::call(name, args) {
        return Some(r);
    }
    if let Some(r) = text::call(name, args) {
        return Some(r);
    }
    if let Some(r) = lookup::call(name, args, ctx) {
        return Some(r);
    }
    if let Some(r) = info::call(name, args) {
        return Some(r);
    }
    if let Some(r) = date::call(name, args) {
        return Some(r);
    }
    None
}

pub fn check_arity(args: &[Arg], min: usize, max: usize) -> Result<(), SpError> {
    if args.len() < min || args.len() > max {
        Err(SpError::value())
    } else {
        Ok(())
    }
}

pub fn scalar(arg: &Arg) -> Result<Value, SpError> {
    arg.scalar()
}

pub fn number(arg: &Arg) -> Result<f64, SpError> {
    arg.scalar()?.to_number()
}

pub fn number_or(arg: &Arg, default: f64) -> Result<f64, SpError> {
    match arg.scalar()? {
        Value::Blank => Ok(default),
        v => v.to_number(),
    }
}

pub fn string(arg: &Arg) -> Result<String, SpError> {
    arg.scalar()?.to_text()
}

pub fn truth(arg: &Arg) -> Result<bool, SpError> {
    arg.scalar()?.to_bool()
}

/// Truncate to an integer argument the way Excel does, rejecting values that
/// no integer type can hold.
pub fn int_arg(arg: &Arg) -> Result<i64, SpError> {
    let n = number(arg)?;
    if !n.is_finite() || n.abs() > 9.0e15 {
        return Err(SpError::num());
    }
    Ok(n.trunc() as i64)
}

/// Flatten to numbers for SUM/AVERAGE/MIN/MAX-style aggregates. Errors always
/// propagate; text and booleans from references are ignored; direct arguments
/// are coerced.
pub fn numbers_propagating(args: &[Arg]) -> Result<Vec<f64>, SpError> {
    let mut out = Vec::new();
    for a in args {
        if a.from_ref {
            for v in a.eval.flatten() {
                match v {
                    Value::Number(n) => out.push(n),
                    Value::Error(e) => return Err(e),
                    _ => {}
                }
            }
        } else {
            match a.scalar()? {
                Value::Number(n) => out.push(n),
                Value::Blank => out.push(0.0),
                Value::Bool(b) => out.push(if b { 1.0 } else { 0.0 }),
                Value::Text(s) => {
                    if let Some(n) = crate::value::parse_number_text(&s) {
                        out.push(n);
                    } else {
                        return Err(SpError::value());
                    }
                }
                Value::Error(e) => return Err(e),
            }
        }
    }
    Ok(out)
}

/// Same as `numbers_propagating` but errors inside references are skipped.
/// Used by COUNT, which must not fail on a column containing #DIV/0!.
pub fn numbers_ignoring_errors(args: &[Arg]) -> Vec<f64> {
    let mut out = Vec::new();
    for a in args {
        if a.from_ref {
            for v in a.eval.flatten() {
                if let Value::Number(n) = v {
                    out.push(n);
                }
            }
        } else if let Ok(v) = a.scalar() {
            match v {
                Value::Number(n) => out.push(n),
                Value::Bool(_) | Value::Blank | Value::Error(_) => {}
                Value::Text(s) => {
                    if let Some(n) = crate::value::parse_number_text(&s) {
                        out.push(n);
                    }
                }
            }
        }
    }
    out
}

pub fn all_values(args: &[Arg]) -> Vec<Value> {
    let mut out = Vec::new();
    for a in args {
        out.extend(a.eval.flatten());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;

    fn direct(v: Value) -> Arg {
        Arg {
            eval: Eval::Value(v),
            origin: None,
            from_ref: false,
        }
    }

    fn range(vals: Vec<Value>) -> Arg {
        Arg {
            eval: Eval::Matrix(Matrix::new(vals.len(), 1, vals)),
            origin: None,
            from_ref: true,
        }
    }

    #[test]
    fn direct_text_coerces_and_range_text_is_ignored() {
        let a = numbers_propagating(&[range(vec![Value::text("3"), Value::Number(4.0)])]).unwrap();
        assert_eq!(a, vec![4.0]);
        let b = numbers_propagating(&[direct(Value::text("3"))]).unwrap();
        assert_eq!(b, vec![3.0]);
        assert!(numbers_propagating(&[direct(Value::text("x"))]).is_err());
    }

    #[test]
    fn errors_propagate_but_count_skips_them() {
        let args = vec![range(vec![
            Value::Number(1.0),
            Value::Error(SpError::div0()),
        ])];
        assert!(numbers_propagating(&args).is_err());
        assert_eq!(numbers_ignoring_errors(&args), vec![1.0]);
    }

    #[test]
    fn bools_and_blanks() {
        assert_eq!(
            numbers_propagating(&[direct(Value::Bool(true))]).unwrap(),
            vec![1.0]
        );
        assert_eq!(
            numbers_propagating(&[direct(Value::Blank)]).unwrap(),
            vec![0.0]
        );
        assert_eq!(
            numbers_ignoring_errors(&[range(vec![Value::Bool(true), Value::Blank])]),
            Vec::<f64>::new()
        );
    }

    #[test]
    fn int_arg_truncates_and_rejects_huge() {
        assert_eq!(int_arg(&direct(Value::Number(3.9))).unwrap(), 3);
        assert_eq!(int_arg(&direct(Value::Number(-3.9))).unwrap(), -3);
        assert!(int_arg(&direct(Value::Number(1e20))).is_err());
    }

    #[test]
    fn number_default_applies_to_blank() {
        assert_eq!(number_or(&direct(Value::Blank), 1.0).unwrap(), 1.0);
        assert_eq!(number_or(&direct(Value::Number(0.0)), 1.0).unwrap(), 0.0);
    }
}

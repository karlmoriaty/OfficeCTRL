// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Type-inspection functions. They are deliberately the only family that looks
// *at* error values instead of propagating them.

use super::{check_arity, number, Arg};
use crate::error::{ErrCode, SpError};
use crate::value::Value;

fn scalar_kind(arg: &Arg) -> Result<Value, SpError> {
    arg.scalar()
}

pub fn call(name: &str, args: &[Arg]) -> Option<Result<Value, SpError>> {
    Some(match name {
        "ISBLANK" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(matches!(scalar_kind(&args[0])?, Value::Blank)))
        })(),
        "ISNUMBER" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(matches!(
                scalar_kind(&args[0])?,
                Value::Number(_)
            )))
        })(),
        "ISTEXT" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(matches!(
                scalar_kind(&args[0])?,
                Value::Text(_)
            )))
        })(),
        "ISNONTEXT" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(!matches!(
                scalar_kind(&args[0])?,
                Value::Text(_)
            )))
        })(),
        "ISLOGICAL" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(matches!(
                scalar_kind(&args[0])?,
                Value::Bool(_)
            )))
        })(),
        "ISREF" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(args[0].origin.is_some()))
        })(),
        "ISERROR" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(scalar_kind(&args[0])?.is_error()))
        })(),
        "ISERR" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(matches!(
                scalar_kind(&args[0])?,
                Value::Error(e) if e.code != ErrCode::NA
            )))
        })(),
        "ISNA" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Bool(matches!(
                scalar_kind(&args[0])?,
                Value::Error(e) if e.code == ErrCode::NA
            )))
        })(),
        "ISEVEN" | "ISODD" => {
            let even = name == "ISEVEN";
            (|| {
                check_arity(args, 1, 1)?;
                let n = number(&args[0])?;
                if !n.is_finite() {
                    return Err(SpError::num());
                }
                let t = n.trunc().abs();
                let is_even = (t % 2.0) == 0.0;
                Ok(Value::Bool(is_even == even))
            })()
        }
        "N" => (|| {
            check_arity(args, 1, 1)?;
            match scalar_kind(&args[0])? {
                Value::Number(n) => Ok(Value::Number(n)),
                Value::Blank => Ok(Value::Number(0.0)),
                Value::Bool(b) => Ok(Value::Number(if b { 1.0 } else { 0.0 })),
                Value::Text(_) => Ok(Value::Number(0.0)),
                Value::Error(e) => Err(e),
            }
        })(),
        "NA" => (|| {
            check_arity(args, 0, 0)?;
            Ok(Value::Error(SpError::na()))
        })(),
        "TYPE" => (|| {
            check_arity(args, 1, 1)?;
            let t = match scalar_kind(&args[0])? {
                Value::Number(_) | Value::Blank => 1.0,
                Value::Text(_) => 2.0,
                Value::Bool(_) => 4.0,
                Value::Error(_) => 16.0,
            };
            Ok(Value::Number(t))
        })(),
        "ERROR.TYPE" => (|| {
            check_arity(args, 1, 1)?;
            let code = match scalar_kind(&args[0])? {
                Value::Error(e) => e.code,
                _ => return Err(SpError::na()),
            };
            let n = match code {
                ErrCode::Null => 1.0,
                ErrCode::Div0 => 2.0,
                ErrCode::Value => 3.0,
                ErrCode::Ref => 4.0,
                ErrCode::Name => 5.0,
                ErrCode::Num => 6.0,
                ErrCode::NA => 7.0,
                ErrCode::Circular => 8.0,
            };
            Ok(Value::Number(n))
        })(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Value};

    fn a(v: Value) -> Arg {
        Arg {
            eval: Eval::Value(v),
            origin: None,
            from_ref: false,
        }
    }

    fn v(name: &str, args: &[Arg]) -> Result<Value, SpError> {
        call(name, args).expect("known")
    }

    #[test]
    fn blank_is_distinct_from_empty_text() {
        assert_eq!(v("ISBLANK", &[a(Value::Blank)]).unwrap(), Value::Bool(true));
        assert_eq!(
            v("ISBLANK", &[a(Value::text(""))]).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            v("ISTEXT", &[a(Value::text(""))]).unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn type_predicates() {
        assert_eq!(
            v("ISNUMBER", &[a(Value::Number(1.0))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("ISLOGICAL", &[a(Value::Bool(true))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("ISERROR", &[a(Value::Error(SpError::na()))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("ISERR", &[a(Value::Error(SpError::na()))]).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            v("ISERR", &[a(Value::Error(SpError::div0()))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("ISNA", &[a(Value::Error(SpError::na()))]).unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn parity() {
        assert_eq!(
            v("ISEVEN", &[a(Value::Number(2.5))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("ISODD", &[a(Value::Number(-3.0))]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("ISEVEN", &[a(Value::Number(0.0))]).unwrap(),
            Value::Bool(true)
        );
    }

    #[test]
    fn n_and_type() {
        assert_eq!(v("N", &[a(Value::Bool(true))]).unwrap(), Value::Number(1.0));
        assert_eq!(v("N", &[a(Value::text("x"))]).unwrap(), Value::Number(0.0));
        assert_eq!(
            v("TYPE", &[a(Value::text("x"))]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(v("TYPE", &[a(Value::Blank)]).unwrap(), Value::Number(1.0));
        assert_eq!(v("NA", &[]).unwrap(), Value::Error(SpError::na()));
    }

    #[test]
    fn error_type_codes() {
        assert_eq!(
            v("ERROR.TYPE", &[a(Value::Error(SpError::div0()))]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            v("ERROR.TYPE", &[a(Value::Error(SpError::na()))]).unwrap(),
            Value::Number(7.0)
        );
        assert_eq!(
            v("ERROR.TYPE", &[a(Value::Number(1.0))]).unwrap_err(),
            SpError::na()
        );
    }
}

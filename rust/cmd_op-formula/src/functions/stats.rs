// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Aggregate and statistical functions. All of them route through the shared
// argument coercion helpers so range-vs-direct semantics stay consistent with
// the rest of the registry.

use super::{
    all_values, check_arity, int_arg, number, numbers_ignoring_errors, numbers_propagating, Arg,
};
use crate::error::SpError;
use crate::value::{compare, Value};
use std::cmp::Ordering;

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn sample_variance(xs: &[f64]) -> Result<f64, SpError> {
    if xs.len() < 2 {
        return Err(SpError::div0());
    }
    let m = mean(xs);
    Ok(xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (xs.len() - 1) as f64)
}

fn population_variance(xs: &[f64]) -> Result<f64, SpError> {
    if xs.is_empty() {
        return Err(SpError::div0());
    }
    let m = mean(xs);
    Ok(xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / xs.len() as f64)
}

pub fn call(name: &str, args: &[Arg]) -> Option<Result<Value, SpError>> {
    Some(match name {
        "SUM" => (|| {
            let xs = numbers_propagating(args)?;
            Ok(Value::number(xs.iter().sum()))
        })(),
        "PRODUCT" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Ok(Value::Number(0.0));
            }
            Ok(Value::number(xs.iter().product()))
        })(),
        "AVERAGE" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Err(SpError::div0());
            }
            Ok(Value::number(mean(&xs)))
        })(),
        "MIN" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Ok(Value::Number(0.0));
            }
            Ok(Value::number(
                xs.iter().copied().fold(f64::INFINITY, f64::min),
            ))
        })(),
        "MAX" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Ok(Value::Number(0.0));
            }
            Ok(Value::number(
                xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ))
        })(),
        "COUNT" => {
            let xs = numbers_ignoring_errors(args);
            Ok(Value::number(xs.len() as f64))
        }
        "COUNTA" => {
            let n = all_values(args).iter().filter(|v| !v.is_blank()).count();
            Ok(Value::number(n as f64))
        }
        "MEDIAN" => (|| {
            if args.is_empty() {
                return Err(SpError::value());
            }
            let mut xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Err(SpError::num());
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            let mid = xs.len() / 2;
            if xs.len() % 2 == 1 {
                Ok(Value::number(xs[mid]))
            } else {
                Ok(Value::number((xs[mid - 1] + xs[mid]) / 2.0))
            }
        })(),
        "LARGE" | "SMALL" => {
            let large = name == "LARGE";
            (|| {
                check_arity(args, 2, 2)?;
                let mut xs = numbers_propagating(&args[..1])?;
                let k = int_arg(&args[1])?;
                if xs.is_empty() || k < 1 || k as usize > xs.len() {
                    return Err(SpError::num());
                }
                xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                let v = if large {
                    xs[xs.len() - k as usize]
                } else {
                    xs[(k - 1) as usize]
                };
                Ok(Value::number(v))
            })()
        }
        "RANK" | "RANK.EQ" => (|| {
            check_arity(args, 2, 3)?;
            let x = number(&args[0])?;
            let xs = numbers_propagating(&args[1..2])?;
            let descending = match args.get(2) {
                Some(a) => number(a)? == 0.0,
                None => true,
            };
            let mut rank = 0usize;
            let mut found = false;
            for v in &xs {
                if (*v - x).abs() == 0.0 {
                    found = true;
                } else if (descending && *v > x) || (!descending && *v < x) {
                    rank += 1;
                }
            }
            if !found {
                return Err(SpError::na());
            }
            Ok(Value::number((rank + 1) as f64))
        })(),
        "STDEV" | "STDEV.S" => (|| {
            let xs = numbers_propagating(args)?;
            sample_variance(&xs).map(|v| Value::number(v.sqrt()))
        })(),
        "STDEVP" | "STDEV.P" => (|| {
            let xs = numbers_propagating(args)?;
            population_variance(&xs).map(|v| Value::number(v.sqrt()))
        })(),
        "VAR" | "VAR.S" => (|| {
            let xs = numbers_propagating(args)?;
            sample_variance(&xs).map(Value::number)
        })(),
        "VARP" | "VAR.P" => (|| {
            let xs = numbers_propagating(args)?;
            population_variance(&xs).map(Value::number)
        })(),
        "DEVSQ" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Err(SpError::num());
            }
            let m = mean(&xs);
            Ok(Value::number(xs.iter().map(|x| (x - m) * (x - m)).sum()))
        })(),
        "AVEDEV" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Err(SpError::num());
            }
            let m = mean(&xs);
            Ok(Value::number(
                xs.iter().map(|x| (x - m).abs()).sum::<f64>() / xs.len() as f64,
            ))
        })(),
        "GEOMEAN" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() || xs.iter().any(|x| *x <= 0.0) {
                return Err(SpError::num());
            }
            let log_sum: f64 = xs.iter().map(|x| x.ln()).sum();
            Ok(Value::number((log_sum / xs.len() as f64).exp()))
        })(),
        "HARMEAN" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() || xs.iter().any(|x| *x <= 0.0) {
                return Err(SpError::num());
            }
            let denom: f64 = xs.iter().map(|x| 1.0 / x).sum();
            Ok(Value::number(xs.len() as f64 / denom))
        })(),
        "MAXA" | "MINA" => {
            // Text counts as 0 and booleans as 1/0; errors propagate.
            (|| {
                let mut acc = if name == "MAXA" {
                    f64::NEG_INFINITY
                } else {
                    f64::INFINITY
                };
                for v in all_values(args) {
                    let n = match v {
                        Value::Number(n) => n,
                        Value::Bool(b) => {
                            if b {
                                1.0
                            } else {
                                0.0
                            }
                        }
                        Value::Text(_) => 0.0,
                        Value::Error(e) => return Err(e),
                        Value::Blank => continue,
                    };
                    acc = if name == "MAXA" {
                        acc.max(n)
                    } else {
                        acc.min(n)
                    };
                }
                if acc.is_infinite() {
                    acc = 0.0;
                }
                Ok(Value::number(acc))
            })()
        }
        "MODE.SNGL" | "MODE" => (|| {
            let xs = numbers_propagating(args)?;
            if xs.is_empty() {
                return Err(SpError::na());
            }
            let mut best = f64::NAN;
            let mut best_count = 1usize;
            for (i, x) in xs.iter().enumerate() {
                let count = xs[i..]
                    .iter()
                    .filter(|y| compare(&Value::Number(**y), &Value::Number(*x)) == Ordering::Equal)
                    .count();
                if count > best_count {
                    best_count = count;
                    best = *x;
                }
            }
            if best_count < 2 {
                return Err(SpError::na());
            }
            Ok(Value::number(best))
        })(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Matrix};

    fn rng(vals: &[f64]) -> Arg {
        Arg {
            eval: Eval::Matrix(Matrix::new(
                vals.len(),
                1,
                vals.iter().map(|v| Value::Number(*v)).collect(),
            )),
            origin: None,
            from_ref: true,
        }
    }

    fn a(v: f64) -> Arg {
        Arg {
            eval: Eval::Value(Value::Number(v)),
            origin: None,
            from_ref: false,
        }
    }

    fn call_v(name: &str, args: &[Arg]) -> Result<Value, SpError> {
        call(name, args).expect("known function")
    }

    #[test]
    fn sum_and_average_use_range_semantics() {
        assert_eq!(
            call_v("SUM", &[rng(&[1.0, 2.0, 3.0])]).unwrap(),
            Value::Number(6.0)
        );
        assert_eq!(call_v("SUM", &[]).unwrap(), Value::Number(0.0));
        assert_eq!(
            call_v("AVERAGE", &[rng(&[1.0, 2.0, 3.0])]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(call_v("AVERAGE", &[rng(&[])]).unwrap_err(), SpError::div0());
        assert_eq!(
            call_v("PRODUCT", &[rng(&[2.0, 3.0, 4.0])]).unwrap(),
            Value::Number(24.0)
        );
    }

    #[test]
    fn min_max_and_count() {
        assert_eq!(
            call_v("MIN", &[rng(&[4.0, -1.0, 7.0])]).unwrap(),
            Value::Number(-1.0)
        );
        assert_eq!(
            call_v("MAX", &[rng(&[4.0, -1.0, 7.0])]).unwrap(),
            Value::Number(7.0)
        );
        assert_eq!(call_v("MIN", &[]).unwrap(), Value::Number(0.0));
        assert_eq!(
            call_v("COUNT", &[rng(&[1.0, 2.0])]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("COUNTA", &[rng(&[1.0, 2.0])]).unwrap(),
            Value::Number(2.0)
        );
    }

    #[test]
    fn median_large_small() {
        assert_eq!(
            call_v("MEDIAN", &[rng(&[3.0, 1.0, 2.0])]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("MEDIAN", &[rng(&[1.0, 2.0, 3.0, 4.0])]).unwrap(),
            Value::Number(2.5)
        );
        assert_eq!(
            call_v("LARGE", &[rng(&[3.0, 1.0, 2.0]), a(2.0)]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("SMALL", &[rng(&[3.0, 1.0, 2.0]), a(1.0)]).unwrap(),
            Value::Number(1.0)
        );
        assert_eq!(
            call_v("LARGE", &[rng(&[3.0]), a(2.0)]).unwrap_err(),
            SpError::num()
        );
    }

    #[test]
    fn deviations_and_ranking() {
        let xs = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        assert_eq!(call_v("STDEVP", &[rng(&xs)]).unwrap(), Value::Number(2.0));
        assert_eq!(call_v("VAR.P", &[rng(&xs)]).unwrap(), Value::Number(4.0));
        assert_eq!(
            call_v("AVEDEV", &[rng(&[2.0, 4.0])]).unwrap(),
            Value::Number(1.0)
        );
        assert_eq!(
            call_v("DEVSQ", &[rng(&[1.0, 3.0])]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("RANK", &[a(4.0), rng(&[2.0, 4.0, 9.0])]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("RANK", &[a(4.0), rng(&[2.0, 4.0, 9.0]), a(1.0)]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("RANK", &[a(5.0), rng(&[2.0, 4.0])]).unwrap_err(),
            SpError::na()
        );
    }

    #[test]
    fn geomean_and_harmean() {
        assert_eq!(
            call_v("GEOMEAN", &[rng(&[2.0, 8.0])]).unwrap(),
            Value::Number(4.0)
        );
        assert_eq!(
            call_v("HARMEAN", &[rng(&[2.0, 4.0])])
                .unwrap()
                .to_number()
                .unwrap(),
            8.0 / 3.0
        );
        assert_eq!(
            call_v("GEOMEAN", &[rng(&[0.0])]).unwrap_err(),
            SpError::num()
        );
    }

    #[test]
    fn mode_needs_a_repeat() {
        assert_eq!(
            call_v("MODE", &[rng(&[1.0, 2.0, 2.0, 3.0])]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call_v("MODE", &[rng(&[1.0, 2.0])]).unwrap_err(),
            SpError::na()
        );
    }
}

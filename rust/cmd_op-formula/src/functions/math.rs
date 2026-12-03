// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Math and engineering functions.
//
// Rounding is the subtle part. Excel rounds the *decimal* value, not the raw
// IEEE-754 one: ROUND(2.675, 2) is 2.68 even though the binary double is
// slightly below 2.675. `decimal_round` therefore re-reads the argument at 15
// significant digits (Excel's own precision) and then rounds that decimal
// exactly with integer arithmetic, which reproduces Excel including the
// half-away-from-zero rule.

use super::{check_arity, int_arg, number, Arg};
use crate::error::SpError;
use crate::value::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoundMode {
    Nearest,
    Up,
    Down,
}

/// Round `x` to `digits` decimal places treating the 15-significant-digit
/// decimal form of `x` as exact. `digits` may be negative (round to tens,
/// hundreds, ...).
fn decimal_round(x: f64, digits: i64, mode: RoundMode) -> Result<f64, SpError> {
    if !(-308..=308).contains(&digits) {
        return Err(SpError::num());
    }
    if x == 0.0 || !x.is_finite() {
        return Ok(x);
    }
    let s = format!("{:.14e}", x.abs());
    let (mant_str, exp_str) = s.split_once('e').ok_or_else(SpError::value)?;
    let digit_text: String = mant_str.chars().filter(|c| c.is_ascii_digit()).collect();
    let mant: i128 = digit_text.parse().map_err(|_| SpError::num())?;
    let exp10: i64 = exp_str.parse::<i64>().map_err(|_| SpError::num())? - 14;
    let shift = digits + exp10;
    let q: i128 = if shift >= 0 {
        if shift > 30 {
            return Ok(x);
        }
        mant.checked_mul(10i128.pow(shift as u32))
            .ok_or_else(SpError::num)?
    } else {
        let cut = (-shift) as u32;
        if cut > 30 {
            match mode {
                RoundMode::Nearest | RoundMode::Down => 0,
                RoundMode::Up => 1,
            }
        } else {
            let div = 10i128.pow(cut);
            let q0 = mant / div;
            let rem = mant % div;
            match mode {
                RoundMode::Down => q0,
                RoundMode::Up => {
                    if rem != 0 {
                        q0 + 1
                    } else {
                        q0
                    }
                }
                RoundMode::Nearest => {
                    if rem * 2 >= div {
                        q0 + 1
                    } else {
                        q0
                    }
                }
            }
        }
    };
    let magnitude = if digits >= 0 {
        let mut text = q.to_string();
        let d = digits as usize;
        if text.len() <= d {
            let pad = d - text.len();
            text = format!("0.{}{}", "0".repeat(pad), text);
        } else {
            text.insert(text.len() - d, '.');
        }
        text.parse::<f64>().map_err(|_| SpError::num())?
    } else {
        q as f64 * 10f64.powi((-digits) as i32)
    };
    Ok(if x < 0.0 { -magnitude } else { magnitude })
}

fn unary(args: &[Arg]) -> Result<f64, SpError> {
    check_arity(args, 1, 1)?;
    number(&args[0])
}

fn f1(args: &[Arg], f: impl Fn(f64) -> Result<f64, SpError>) -> Result<Value, SpError> {
    let x = unary(args)?;
    f(x).map(Value::number)
}

fn round_like(args: &[Arg], mode: RoundMode) -> Result<Value, SpError> {
    check_arity(args, 1, 2)?;
    let x = number(&args[0])?;
    let digits = match args.get(1) {
        Some(a) => int_arg(a)?,
        None => 0,
    };
    decimal_round(x, digits, mode).map(Value::number)
}

fn factorial(n: i64) -> Result<f64, SpError> {
    if !(0..=170).contains(&n) {
        return Err(SpError::num());
    }
    let mut acc = 1.0f64;
    for i in 2..=n {
        acc *= i as f64;
    }
    Ok(acc)
}

fn combin(n: i64, k: i64) -> Result<f64, SpError> {
    if n < 0 || k < 0 || k > n {
        return Err(SpError::num());
    }
    let k = k.min(n - k);
    let mut acc = 1.0f64;
    for i in 1..=k {
        acc = acc * (n - k + i) as f64 / i as f64;
    }
    if acc.is_finite() && acc <= 1.7976931348623157e308 {
        Ok(acc.round())
    } else {
        Err(SpError::num())
    }
}

fn permut(n: i64, k: i64) -> Result<f64, SpError> {
    if n < 0 || k < 0 || k > n {
        return Err(SpError::num());
    }
    let mut acc = 1.0f64;
    for i in 0..k {
        acc *= (n - i) as f64;
    }
    if acc.is_finite() {
        Ok(acc.round())
    } else {
        Err(SpError::num())
    }
}

fn gcd2(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm2(a: i64, b: i64) -> Result<i64, SpError> {
    if a == 0 || b == 0 {
        return Ok(0);
    }
    let g = gcd2(a, b);
    let l = (a / g).checked_mul(b).ok_or_else(SpError::num)?;
    Ok(l.abs())
}

fn even_odd(x: f64, want_even: bool) -> Result<Value, SpError> {
    if !x.is_finite() {
        return Err(SpError::num());
    }
    let ax = x.abs();
    let mut m = ax.ceil();
    let parity_ok = |v: f64| {
        if want_even {
            v % 2.0 == 0.0
        } else {
            v % 2.0 == 1.0
        }
    };
    while !parity_ok(m) {
        m += 1.0;
    }
    Ok(Value::number(if x < 0.0 { -m } else { m }))
}

fn ceiling_floor(args: &[Arg], ceil: bool) -> Result<Value, SpError> {
    check_arity(args, 2, 2)?;
    let n = number(&args[0])?;
    let s = number(&args[1])?;
    if s == 0.0 {
        return Ok(Value::Number(0.0));
    }
    if n == 0.0 {
        return Ok(Value::Number(0.0));
    }
    if n > 0.0 && s < 0.0 {
        return Err(SpError::num());
    }
    let q = n / s;
    let rounded = if ceil { q.ceil() } else { q.floor() };
    Ok(Value::number(rounded * s))
}

pub fn call(name: &str, args: &[Arg]) -> Option<Result<Value, SpError>> {
    Some(match name {
        "ABS" => f1(args, |x| Ok(x.abs())),
        "SIGN" => f1(args, |x| {
            Ok(if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            })
        }),
        "INT" => f1(args, |x| Ok(x.floor())),
        "TRUNC" => round_like(args, RoundMode::Down),
        "ROUND" => round_like(args, RoundMode::Nearest),
        "ROUNDUP" => round_like(args, RoundMode::Up),
        "ROUNDDOWN" => round_like(args, RoundMode::Down),
        "MROUND" => {
            let r = (|| {
                check_arity(args, 2, 2)?;
                let n = number(&args[0])?;
                let m = number(&args[1])?;
                if m == 0.0 {
                    return Ok(Value::Number(0.0));
                }
                if (n > 0.0) != (m > 0.0) {
                    return Err(SpError::num());
                }
                let k = (n / m).abs();
                let r = decimal_round(k, 0, RoundMode::Nearest)?;
                Ok(Value::number(r * m.abs() * n.signum()))
            })();
            r
        }
        "MOD" => (|| {
            check_arity(args, 2, 2)?;
            let n = number(&args[0])?;
            let d = number(&args[1])?;
            if d == 0.0 {
                return Err(SpError::div0());
            }
            Ok(Value::number(n - d * (n / d).floor()))
        })(),
        "QUOTIENT" => (|| {
            check_arity(args, 2, 2)?;
            let n = number(&args[0])?;
            let d = number(&args[1])?;
            if d == 0.0 {
                return Err(SpError::div0());
            }
            Ok(Value::number((n / d).trunc()))
        })(),
        "POWER" => (|| {
            check_arity(args, 2, 2)?;
            let a = number(&args[0])?;
            let b = number(&args[1])?;
            if a == 0.0 && b == 0.0 {
                return Err(SpError::num());
            }
            if a < 0.0 && b.fract() != 0.0 {
                return Err(SpError::num());
            }
            Ok(Value::number(a.powf(b)))
        })(),
        "SQRT" => f1(args, |x| {
            if x < 0.0 {
                Err(SpError::num())
            } else {
                Ok(x.sqrt())
            }
        }),
        "SQRTPI" => f1(args, |x| {
            if x < 0.0 {
                Err(SpError::num())
            } else {
                Ok((x * std::f64::consts::PI).sqrt())
            }
        }),
        "EXP" => f1(args, |x| Ok(x.exp())),
        "LN" => f1(args, |x| {
            if x <= 0.0 {
                Err(SpError::num())
            } else {
                Ok(x.ln())
            }
        }),
        "LOG10" => f1(args, |x| {
            if x <= 0.0 {
                Err(SpError::num())
            } else {
                Ok(x.log10())
            }
        }),
        "LOG" => (|| {
            check_arity(args, 1, 2)?;
            let x = number(&args[0])?;
            let base = match args.get(1) {
                Some(a) => number(a)?,
                None => 10.0,
            };
            if x <= 0.0 || base <= 0.0 {
                return Err(SpError::num());
            }
            if base == 1.0 {
                return Err(SpError::div0());
            }
            Ok(Value::number(x.log(base)))
        })(),
        "PI" => {
            let r = (|| {
                check_arity(args, 0, 0)?;
                Ok(Value::Number(std::f64::consts::PI))
            })();
            r
        }
        "SIN" => f1(args, |x| Ok(x.sin())),
        "COS" => f1(args, |x| Ok(x.cos())),
        "TAN" => f1(args, |x| Ok(x.tan())),
        "ASIN" => f1(args, |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(SpError::num())
            } else {
                Ok(x.asin())
            }
        }),
        "ACOS" => f1(args, |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(SpError::num())
            } else {
                Ok(x.acos())
            }
        }),
        "ATAN" => f1(args, |x| Ok(x.atan())),
        "ATAN2" => (|| {
            check_arity(args, 2, 2)?;
            let x = number(&args[0])?;
            let y = number(&args[1])?;
            if x == 0.0 && y == 0.0 {
                return Err(SpError::div0());
            }
            Ok(Value::number(y.atan2(x)))
        })(),
        "DEGREES" => f1(args, |x| Ok(x.to_degrees())),
        "RADIANS" => f1(args, |x| Ok(x.to_radians())),
        "SINH" => f1(args, |x| Ok(x.sinh())),
        "COSH" => f1(args, |x| Ok(x.cosh())),
        "TANH" => f1(args, |x| Ok(x.tanh())),
        "FACT" => {
            let r = (|| {
                check_arity(args, 1, 1)?;
                factorial(int_arg(&args[0])?).map(Value::number)
            })();
            r
        }
        "FACTDOUBLE" => {
            let r = (|| {
                check_arity(args, 1, 1)?;
                let n = int_arg(&args[0])?;
                if n < -1 {
                    return Err(SpError::num());
                }
                let mut acc = 1.0f64;
                let mut i = n;
                while i > 0 {
                    acc *= i as f64;
                    i -= 2;
                }
                Ok(Value::number(acc))
            })();
            r
        }
        "COMBIN" => {
            let r = (|| {
                check_arity(args, 2, 2)?;
                combin(int_arg(&args[0])?, int_arg(&args[1])?).map(Value::number)
            })();
            r
        }
        "PERMUT" => {
            let r = (|| {
                check_arity(args, 2, 2)?;
                permut(int_arg(&args[0])?, int_arg(&args[1])?).map(Value::number)
            })();
            r
        }
        "GCD" => {
            let r = (|| {
                check_arity(args, 1, 255)?;
                let mut g = 0i64;
                for a in args {
                    let n = int_arg(a)?;
                    if n < 0 {
                        return Err(SpError::num());
                    }
                    g = gcd2(g, n);
                }
                Ok(Value::number(g as f64))
            })();
            r
        }
        "LCM" => {
            let r = (|| {
                check_arity(args, 1, 255)?;
                let mut l = 1i64;
                for a in args {
                    let n = int_arg(a)?;
                    if n < 0 {
                        return Err(SpError::num());
                    }
                    l = lcm2(l, n)?;
                }
                Ok(Value::number(l as f64))
            })();
            r
        }
        "CEILING" | "CEILING.MATH" => ceiling_floor(args, true),
        "FLOOR" | "FLOOR.MATH" => ceiling_floor(args, false),
        "EVEN" => {
            let r = (|| {
                check_arity(args, 1, 1)?;
                even_odd(number(&args[0])?, true)
            })();
            r
        }
        "ODD" => {
            let r = (|| {
                check_arity(args, 1, 1)?;
                even_odd(number(&args[0])?, false)
            })();
            r
        }
        "SUMPRODUCT" => {
            let r = (|| {
                check_arity(args, 1, 255)?;
                let mats: Vec<_> = args.iter().map(|a| a.matrix()).collect();
                let rows = mats[0].rows;
                let cols = mats[0].cols;
                if mats.iter().any(|m| m.rows != rows || m.cols != cols) {
                    return Err(SpError::value());
                }
                let mut acc = 0.0f64;
                for i in 0..rows * cols {
                    let mut prod = 1.0f64;
                    for m in &mats {
                        match &m.cells[i] {
                            Value::Number(n) => prod *= n,
                            Value::Error(e) => return Err(*e),
                            _ => prod *= 0.0,
                        }
                    }
                    acc += prod;
                }
                Ok(Value::number(acc))
            })();
            r
        }
        "SERIESSUM" => {
            let r = (|| {
                check_arity(args, 4, 4)?;
                let x = number(&args[0])?;
                let n = number(&args[1])?;
                let m = number(&args[2])?;
                let coeffs = args[3].eval.flatten();
                let mut acc = 0.0f64;
                let mut power = n;
                for c in coeffs {
                    match c {
                        Value::Number(a) => {
                            acc += a * x.powf(power);
                            power += m;
                        }
                        Value::Error(e) => return Err(e),
                        _ => {
                            power += m;
                        }
                    }
                }
                Ok(Value::number(acc))
            })();
            r
        }
        "RAND" | "RANDBETWEEN" => Err(SpError::with(
            crate::error::ErrCode::Value,
            "volatile functions are not supported by the conformance oracle",
        )),
        "ROMAN" => {
            let r = (|| {
                check_arity(args, 1, 2)?;
                let mut n = int_arg(&args[0])?;
                if !(0..=3999).contains(&n) {
                    return Err(SpError::value());
                }
                let table: &[(i64, &str)] = &[
                    (1000, "M"),
                    (900, "CM"),
                    (500, "D"),
                    (400, "CD"),
                    (100, "C"),
                    (90, "XC"),
                    (50, "L"),
                    (40, "XL"),
                    (10, "X"),
                    (9, "IX"),
                    (5, "V"),
                    (4, "IV"),
                    (1, "I"),
                ];
                let mut out = String::new();
                for (value, symbol) in table {
                    while n >= *value {
                        out.push_str(symbol);
                        n -= *value;
                    }
                }
                Ok(Value::Text(out))
            })();
            r
        }
        "ARABIC" => {
            let r = (|| {
                check_arity(args, 1, 1)?;
                let s = super::string(&args[0])?.to_ascii_uppercase();
                if s.is_empty() {
                    return Ok(Value::Number(0.0));
                }
                let mut total = 0i64;
                let mut prev = 0i64;
                for ch in s.chars().rev() {
                    let v = match ch {
                        'I' => 1,
                        'V' => 5,
                        'X' => 10,
                        'L' => 50,
                        'C' => 100,
                        'D' => 500,
                        'M' => 1000,
                        '-' => {
                            total = -total;
                            0
                        }
                        _ => return Err(SpError::value()),
                    };
                    if v < prev {
                        total -= v;
                    } else {
                        total += v;
                        prev = v;
                    }
                }
                if !(0..=3999).contains(&total) {
                    return Err(SpError::value());
                }
                Ok(Value::number(total as f64))
            })();
            r
        }
        "COUNTBLANK" => {
            let r = (|| {
                check_arity(args, 1, 1)?;
                let n = args[0]
                    .eval
                    .flatten()
                    .iter()
                    .filter(|v| {
                        matches!(v, Value::Blank) || matches!(v, Value::Text(s) if s.is_empty())
                    })
                    .count();
                Ok(Value::number(n as f64))
            })();
            r
        }
        "SUMSQ" => {
            let r = (|| {
                let ns = super::numbers_propagating(args)?;
                Ok(Value::number(ns.iter().map(|x| x * x).sum()))
            })();
            r
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Value};

    fn a(v: f64) -> Arg {
        Arg {
            eval: Eval::Value(Value::Number(v)),
            origin: None,
            from_ref: false,
        }
    }

    fn r(args: &[Arg]) -> Result<Value, SpError> {
        call("ROUND", args).expect("known")
    }

    #[test]
    fn decimal_rounding_matches_excel_edge_case() {
        assert_eq!(r(&[a(2.675), a(2.0)]).unwrap(), Value::Number(2.68));
        assert_eq!(r(&[a(-2.675), a(2.0)]).unwrap(), Value::Number(-2.68));
        assert_eq!(r(&[a(2.5), a(0.0)]).unwrap(), Value::Number(3.0));
        assert_eq!(r(&[a(1.005), a(2.0)]).unwrap(), Value::Number(1.01));
        assert_eq!(r(&[a(1234.5678), a(-2.0)]).unwrap(), Value::Number(1200.0));
        assert_eq!(r(&[a(0.129), a(2.0)]).unwrap(), Value::Number(0.13));
    }

    #[test]
    fn round_up_and_down_are_directional() {
        let up = call("ROUNDUP", &[a(1.234), a(2.0)]).unwrap().unwrap();
        assert_eq!(up, Value::Number(1.24));
        let down = call("ROUNDDOWN", &[a(1.239), a(2.0)]).unwrap().unwrap();
        assert_eq!(down, Value::Number(1.23));
        let neg = call("ROUNDUP", &[a(-1.231), a(2.0)]).unwrap().unwrap();
        assert_eq!(neg, Value::Number(-1.24));
    }

    #[test]
    fn int_trunc_and_mod() {
        assert_eq!(
            call("INT", &[a(-1.5)]).unwrap().unwrap(),
            Value::Number(-2.0)
        );
        assert_eq!(
            call("TRUNC", &[a(-1.5)]).unwrap().unwrap(),
            Value::Number(-1.0)
        );
        assert_eq!(
            call("MOD", &[a(-3.0), a(2.0)]).unwrap().unwrap(),
            Value::Number(1.0)
        );
        assert_eq!(
            call("MOD", &[a(3.0), a(0.0)]).unwrap().unwrap_err(),
            SpError::div0()
        );
        assert_eq!(
            call("QUOTIENT", &[a(-7.0), a(2.0)]).unwrap().unwrap(),
            Value::Number(-3.0)
        );
    }

    #[test]
    fn ceilings_and_floors() {
        assert_eq!(
            call("CEILING", &[a(2.5), a(2.0)]).unwrap().unwrap(),
            Value::Number(4.0)
        );
        assert_eq!(
            call("CEILING", &[a(-2.5), a(2.0)]).unwrap().unwrap(),
            Value::Number(-2.0)
        );
        assert_eq!(
            call("CEILING", &[a(2.5), a(-2.0)]).unwrap().unwrap_err(),
            SpError::num()
        );
        assert_eq!(
            call("FLOOR", &[a(2.5), a(2.0)]).unwrap().unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call("FLOOR", &[a(-2.5), a(2.0)]).unwrap().unwrap(),
            Value::Number(-4.0)
        );
    }

    #[test]
    fn combinatorial_functions() {
        assert_eq!(
            call("FACT", &[a(5.0)]).unwrap().unwrap(),
            Value::Number(120.0)
        );
        assert_eq!(
            call("FACT", &[a(-1.0)]).unwrap().unwrap_err(),
            SpError::num()
        );
        assert_eq!(
            call("COMBIN", &[a(5.0), a(2.0)]).unwrap().unwrap(),
            Value::Number(10.0)
        );
        assert_eq!(
            call("PERMUT", &[a(5.0), a(2.0)]).unwrap().unwrap(),
            Value::Number(20.0)
        );
        assert_eq!(
            call("GCD", &[a(12.0), a(18.0)]).unwrap().unwrap(),
            Value::Number(6.0)
        );
        assert_eq!(
            call("LCM", &[a(4.0), a(6.0)]).unwrap().unwrap(),
            Value::Number(12.0)
        );
    }

    #[test]
    fn even_odd_round_away_from_zero() {
        assert_eq!(
            call("EVEN", &[a(1.5)]).unwrap().unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call("EVEN", &[a(2.0)]).unwrap().unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            call("EVEN", &[a(-1.5)]).unwrap().unwrap(),
            Value::Number(-2.0)
        );
        assert_eq!(call("ODD", &[a(2.0)]).unwrap().unwrap(), Value::Number(3.0));
        assert_eq!(
            call("ODD", &[a(-2.0)]).unwrap().unwrap(),
            Value::Number(-3.0)
        );
    }

    #[test]
    fn mround_and_domains() {
        assert_eq!(
            call("MROUND", &[a(10.0), a(3.0)]).unwrap().unwrap(),
            Value::Number(9.0)
        );
        assert_eq!(
            call("MROUND", &[a(10.0), a(-3.0)]).unwrap().unwrap_err(),
            SpError::num()
        );
        assert_eq!(
            call("SQRT", &[a(-1.0)]).unwrap().unwrap_err(),
            SpError::num()
        );
        assert_eq!(
            call("LOG", &[a(8.0), a(2.0)]).unwrap().unwrap(),
            Value::Number(3.0)
        );
        assert_eq!(
            call("LOG", &[a(8.0), a(1.0)]).unwrap().unwrap_err(),
            SpError::div0()
        );
    }

    #[test]
    fn roman_round_trip() {
        assert_eq!(
            call("ROMAN", &[a(1994.0)]).unwrap().unwrap(),
            Value::text("MCMXCIV")
        );
        let text = Arg {
            eval: Eval::Value(Value::text("MCMXCIV")),
            origin: None,
            from_ref: false,
        };
        assert_eq!(
            call("ARABIC", &[text]).unwrap().unwrap(),
            Value::Number(1994.0)
        );
    }

    #[test]
    fn f1_reports_domain_errors() {
        assert_eq!(
            call("SQRT", &[a(9.0)]).unwrap().unwrap(),
            Value::Number(3.0)
        );
        assert_eq!(
            call("PI", &[]).unwrap().unwrap().to_number().unwrap(),
            std::f64::consts::PI
        );
    }
}

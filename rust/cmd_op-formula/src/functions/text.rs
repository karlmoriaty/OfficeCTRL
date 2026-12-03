// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Text functions. Excel measures text in UTF-16 code units (LEN("😀") is 2),
// so slicing helpers work on the UTF-16 view rather than on Rust `char`s.

use super::{check_arity, number, number_or, string, Arg};
use crate::error::SpError;
use crate::value::{parse_number_text, Value};

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// 0-based UTF-16 slice; out-of-range bounds are clamped like Excel's LEFT and
/// RIGHT which accept counts larger than the string.
fn utf16_slice(s: &str, start: usize, count: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    if start >= units.len() {
        return String::new();
    }
    let end = start.saturating_add(count).min(units.len());
    String::from_utf16_lossy(&units[start..end])
}

fn trim_spaces(s: &str) -> String {
    s.split(' ')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn proper_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start_of_word = true;
    for ch in s.chars() {
        if ch.is_alphabetic() {
            if start_of_word {
                for u in ch.to_uppercase() {
                    out.push(u);
                }
            } else {
                for u in ch.to_lowercase() {
                    out.push(u);
                }
            }
            start_of_word = false;
        } else {
            out.push(ch);
            start_of_word = true;
        }
    }
    out
}

/// VALUE's coercion: optional currency sign and thousands separators, optional
/// trailing percent, otherwise ordinary numeric text.
fn parse_value_text(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (t, percent) = match t.strip_suffix('%') {
        Some(rest) => (rest.trim(), true),
        None => (t, false),
    };
    let t = t.strip_prefix('$').unwrap_or(t).trim();
    let cleaned: String = t.chars().filter(|c| *c != ',').collect();
    let n = parse_number_text(&cleaned)?;
    Some(if percent { n / 100.0 } else { n })
}

pub fn call(name: &str, args: &[Arg]) -> Option<Result<Value, SpError>> {
    Some(match name {
        "LEN" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::number(utf16_len(&string(&args[0])?) as f64))
        })(),
        "LEFT" => (|| {
            check_arity(args, 1, 2)?;
            let s = string(&args[0])?;
            let n = match args.get(1) {
                Some(a) => number_or(a, 1.0)?,
                None => 1.0,
            };
            if n < 0.0 {
                return Err(SpError::value());
            }
            Ok(Value::Text(utf16_slice(&s, 0, n as usize)))
        })(),
        "RIGHT" => (|| {
            check_arity(args, 1, 2)?;
            let s = string(&args[0])?;
            let n = match args.get(1) {
                Some(a) => number_or(a, 1.0)?,
                None => 1.0,
            };
            if n < 0.0 {
                return Err(SpError::value());
            }
            let len = utf16_len(&s);
            let count = (n as usize).min(len);
            Ok(Value::Text(utf16_slice(&s, len - count, count)))
        })(),
        "MID" => (|| {
            check_arity(args, 3, 3)?;
            let s = string(&args[0])?;
            let start = number(&args[1])?;
            let len = number(&args[2])?;
            if start < 1.0 || len < 0.0 {
                return Err(SpError::value());
            }
            Ok(Value::Text(utf16_slice(
                &s,
                start as usize - 1,
                len as usize,
            )))
        })(),
        "TRIM" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Text(trim_spaces(
                string(&args[0])?.trim_matches(' '),
            )))
        })(),
        "CLEAN" => (|| {
            check_arity(args, 1, 1)?;
            let s: String = string(&args[0])?
                .chars()
                .filter(|c| !c.is_control())
                .collect();
            Ok(Value::Text(s))
        })(),
        "UPPER" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Text(string(&args[0])?.to_uppercase()))
        })(),
        "LOWER" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Text(string(&args[0])?.to_lowercase()))
        })(),
        "PROPER" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::Text(proper_case(&string(&args[0])?)))
        })(),
        "CONCAT" | "CONCATENATE" => (|| {
            check_arity(args, 1, 255)?;
            let mut out = String::new();
            for a in args {
                for v in a.eval.flatten() {
                    if let Value::Error(e) = v {
                        return Err(e);
                    }
                    out.push_str(&v.to_text()?);
                }
            }
            Ok(Value::Text(out))
        })(),
        "TEXTJOIN" => (|| {
            check_arity(args, 3, 255)?;
            let delim = string(&args[0])?;
            let ignore_empty = super::truth(&args[1])?;
            let mut parts = Vec::new();
            for a in &args[2..] {
                for v in a.eval.flatten() {
                    if let Value::Error(e) = v {
                        return Err(e);
                    }
                    let t = v.to_text()?;
                    if ignore_empty && t.is_empty() {
                        continue;
                    }
                    parts.push(t);
                }
            }
            Ok(Value::Text(parts.join(&delim)))
        })(),
        "EXACT" => (|| {
            check_arity(args, 2, 2)?;
            Ok(Value::Bool(string(&args[0])? == string(&args[1])?))
        })(),
        "FIND" | "SEARCH" => {
            let sensitive = name == "FIND";
            (|| {
                check_arity(args, 2, 3)?;
                let needle = string(&args[0])?;
                let hay = string(&args[1])?;
                let start = match args.get(2) {
                    Some(a) => number(a)?,
                    None => 1.0,
                };
                if start < 1.0 {
                    return Err(SpError::value());
                }
                let start_units = start as usize - 1;
                if start_units > utf16_len(&hay) {
                    return Err(SpError::value());
                }
                let hay_units: Vec<u16> = hay.encode_utf16().collect();
                let needle_units: Vec<u16> = needle.encode_utf16().collect();
                if needle_units.is_empty() {
                    return Ok(Value::number(start));
                }
                let hay_cmp = if sensitive {
                    hay_units
                } else {
                    hay_units
                        .iter()
                        .map(|u| (*u as u8 as char).to_ascii_lowercase() as u16)
                        .collect()
                };
                let needle_cmp = if sensitive {
                    needle_units
                } else {
                    needle_units
                        .iter()
                        .map(|u| (*u as u8 as char).to_ascii_lowercase() as u16)
                        .collect()
                };
                if needle_cmp.len() > hay_cmp.len() {
                    return Err(SpError::value());
                }
                let mut pos = None;
                for i in start_units..=hay_cmp.len().saturating_sub(needle_cmp.len()) {
                    if hay_cmp[i..i + needle_cmp.len()] == needle_cmp[..] {
                        pos = Some(i);
                        break;
                    }
                }
                match pos {
                    Some(i) => Ok(Value::number((i + 1) as f64)),
                    None => Err(SpError::value()),
                }
            })()
        }
        "SUBSTITUTE" => (|| {
            check_arity(args, 3, 4)?;
            let s = string(&args[0])?;
            let old = string(&args[1])?;
            let new = string(&args[2])?;
            if old.is_empty() {
                return Ok(Value::Text(s));
            }
            match args.get(3) {
                None => Ok(Value::Text(s.replace(&old, &new))),
                Some(a) => {
                    let instance = number(a)?;
                    if instance < 1.0 {
                        return Err(SpError::value());
                    }
                    let instance = instance as usize;
                    let mut out = String::with_capacity(s.len());
                    let mut rest = s.as_str();
                    let mut seen = 0usize;
                    while let Some(idx) = rest.find(&old) {
                        out.push_str(&rest[..idx]);
                        seen += 1;
                        if seen == instance {
                            out.push_str(&new);
                            out.push_str(&rest[idx + old.len()..]);
                            return Ok(Value::Text(out));
                        }
                        out.push_str(&old);
                        rest = &rest[idx + old.len()..];
                    }
                    out.push_str(rest);
                    Ok(Value::Text(out))
                }
            }
        })(),
        "REPT" => (|| {
            check_arity(args, 2, 2)?;
            let s = string(&args[0])?;
            let n = number(&args[1])?;
            if n < 0.0 {
                return Err(SpError::value());
            }
            let n = n as usize;
            if s.len().saturating_mul(n) > 32767 {
                return Err(SpError::value());
            }
            Ok(Value::Text(s.repeat(n)))
        })(),
        "VALUE" => (|| {
            check_arity(args, 1, 1)?;
            match args[0].scalar()? {
                Value::Number(n) => Ok(Value::Number(n)),
                v => match parse_value_text(&v.to_text()?) {
                    Some(n) => Ok(Value::number(n)),
                    None => Err(SpError::value()),
                },
            }
        })(),
        "T" => (|| {
            check_arity(args, 1, 1)?;
            match args[0].scalar()? {
                Value::Text(s) => Ok(Value::Text(s)),
                Value::Error(e) => Err(e),
                _ => Ok(Value::Text(String::new())),
            }
        })(),
        "CHAR" => (|| {
            check_arity(args, 1, 1)?;
            let n = number(&args[0])?;
            if !(1.0..=65535.0).contains(&n) {
                return Err(SpError::value());
            }
            match char::from_u32(n as u32) {
                Some(c) => Ok(Value::Text(c.to_string())),
                None => Err(SpError::value()),
            }
        })(),
        "CODE" => (|| {
            check_arity(args, 1, 1)?;
            let s = string(&args[0])?;
            match s.encode_utf16().next() {
                Some(u) => Ok(Value::number(u as f64)),
                None => Err(SpError::value()),
            }
        })(),
        "DOLLAR" => (|| {
            check_arity(args, 1, 2)?;
            let n = number(&args[0])?;
            let decimals = match args.get(1) {
                Some(a) => number(a)? as i64,
                None => 2,
            };
            let sign = if n < 0.0 { "-" } else { "" };
            let text = format!("{sign}${}", format_thousands(n.abs(), decimals));
            Ok(Value::Text(text))
        })(),
        _ => return None,
    })
}

/// `1234.5` with 2 decimals -> "1,234.50". Used by DOLLAR only.
fn format_thousands(x: f64, decimals: i64) -> String {
    let decimals = decimals.clamp(0, 15) as usize;
    let rounded = format!("{:.*}", decimals, x);
    let (int_part, frac) = match rounded.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (rounded, None),
    };
    let mut grouped = String::new();
    for (i, ch) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    match frac {
        Some(f) => format!("{grouped}.{f}"),
        None => grouped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Matrix};

    fn s(v: &str) -> Arg {
        Arg {
            eval: Eval::Value(Value::text(v)),
            origin: None,
            from_ref: false,
        }
    }

    fn n(v: f64) -> Arg {
        Arg {
            eval: Eval::Value(Value::Number(v)),
            origin: None,
            from_ref: false,
        }
    }

    fn v(name: &str, args: &[Arg]) -> Result<Value, SpError> {
        call(name, args).expect("known")
    }

    #[test]
    fn len_counts_utf16_units() {
        assert_eq!(v("LEN", &[s("hello")]).unwrap(), Value::Number(5.0));
        assert_eq!(v("LEN", &[s("héllo")]).unwrap(), Value::Number(5.0));
        assert_eq!(v("LEN", &[s("😀")]).unwrap(), Value::Number(2.0));
    }

    #[test]
    fn left_right_mid() {
        assert_eq!(v("LEFT", &[s("abcdef")]).unwrap(), Value::text("a"));
        assert_eq!(
            v("LEFT", &[s("abcdef"), n(3.0)]).unwrap(),
            Value::text("abc")
        );
        assert_eq!(v("LEFT", &[s("abc"), n(99.0)]).unwrap(), Value::text("abc"));
        assert_eq!(
            v("RIGHT", &[s("abcdef"), n(2.0)]).unwrap(),
            Value::text("ef")
        );
        assert_eq!(
            v("MID", &[s("abcdef"), n(2.0), n(3.0)]).unwrap(),
            Value::text("bcd")
        );
        assert_eq!(
            v("MID", &[s("abcdef"), n(0.0), n(2.0)]).unwrap_err(),
            SpError::value()
        );
        assert_eq!(
            v("LEFT", &[s("abc"), n(-1.0)]).unwrap_err(),
            SpError::value()
        );
    }

    #[test]
    fn trim_collapses_internal_runs() {
        assert_eq!(
            v("TRIM", &[s("  a  b   c  ")]).unwrap(),
            Value::text("a b c")
        );
        assert_eq!(v("TRIM", &[s("   ")]).unwrap(), Value::text(""));
    }

    #[test]
    fn case_functions() {
        assert_eq!(v("UPPER", &[s("aBc")]).unwrap(), Value::text("ABC"));
        assert_eq!(v("LOWER", &[s("aBc")]).unwrap(), Value::text("abc"));
        assert_eq!(
            v("PROPER", &[s("hello WORLD o'neil")]).unwrap(),
            Value::text("Hello World O'Neil")
        );
    }

    #[test]
    fn concat_family() {
        assert_eq!(
            v("CONCAT", &[s("a"), n(1.0), s("b")]).unwrap(),
            Value::text("a1b")
        );
        let r = Arg {
            eval: Eval::Matrix(Matrix::new(
                2,
                1,
                vec![Value::text("x"), Value::Number(2.0)],
            )),
            origin: None,
            from_ref: true,
        };
        assert_eq!(v("CONCATENATE", &[r]).unwrap(), Value::text("x2"));
        assert_eq!(
            v(
                "TEXTJOIN",
                &[
                    s("-"),
                    Arg {
                        eval: Eval::Value(Value::Bool(true)),
                        origin: None,
                        from_ref: false
                    },
                    s("a"),
                    s(""),
                    s("c")
                ]
            )
            .unwrap(),
            Value::text("a-c")
        );
    }

    #[test]
    fn find_and_search_positions() {
        assert_eq!(
            v("FIND", &[s("b"), s("abcabc")]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            v("FIND", &[s("b"), s("abcabc"), n(3.0)]).unwrap(),
            Value::Number(5.0)
        );
        assert_eq!(
            v("SEARCH", &[s("B"), s("abcabc")]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            v("FIND", &[s("B"), s("abcabc")]).unwrap_err(),
            SpError::value()
        );
        assert_eq!(
            v("FIND", &[s("z"), s("abc")]).unwrap_err(),
            SpError::value()
        );
    }

    #[test]
    fn substitute_first_or_all() {
        assert_eq!(
            v("SUBSTITUTE", &[s("a-b-c"), s("-"), s("+")]).unwrap(),
            Value::text("a+b+c")
        );
        assert_eq!(
            v("SUBSTITUTE", &[s("a-b-c"), s("-"), s("+"), n(2.0)]).unwrap(),
            Value::text("a-b+c")
        );
    }

    #[test]
    fn rept_value_char_code() {
        assert_eq!(
            v("REPT", &[s("ab"), n(3.0)]).unwrap(),
            Value::text("ababab")
        );
        assert_eq!(
            v("VALUE", &[s("$1,234.50")]).unwrap(),
            Value::Number(1234.5)
        );
        assert_eq!(v("VALUE", &[s("50%")]).unwrap(), Value::Number(0.5));
        assert_eq!(v("VALUE", &[s("nope")]).unwrap_err(), SpError::value());
        assert_eq!(v("CHAR", &[n(65.0)]).unwrap(), Value::text("A"));
        assert_eq!(v("CODE", &[s("A")]).unwrap(), Value::Number(65.0));
    }

    #[test]
    fn exact_is_case_sensitive() {
        assert_eq!(
            v("EXACT", &[s("abc"), s("abc")]).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            v("EXACT", &[s("abc"), s("ABC")]).unwrap(),
            Value::Bool(false)
        );
    }

    #[test]
    fn t_and_dollar() {
        assert_eq!(v("T", &[s("x")]).unwrap(), Value::text("x"));
        assert_eq!(v("T", &[n(5.0)]).unwrap(), Value::text(""));
        assert_eq!(
            v("DOLLAR", &[n(1234.5), n(2.0)]).unwrap(),
            Value::text("$1,234.50")
        );
    }
}

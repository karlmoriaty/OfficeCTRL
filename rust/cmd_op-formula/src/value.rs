// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Scalar values, matrices and the coercion rules that connect them.
//
// Excel's coercion model is the part most re-implementations get wrong, so it
// lives in one place with the rules spelled out:
//
//   arithmetic: Blank -> 0, Bool -> 1/0, numeric Text -> number, other -> #VALUE!
//   concatenation: Blank -> "", Bool -> "TRUE"/"FALSE", Number -> General text
//   comparison: Blank=0 vs numbers, Blank="" vs text, text is case-insensitive,
//               and the type order for mixed comparisons is number < text < bool
//   aggregation: text and booleans that arrive *through a range* are ignored;
//               the same values passed *directly* to a function are coerced.

use crate::error::{ErrCode, SpError};
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Blank,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(SpError),
}

impl Value {
    pub fn number(n: f64) -> Value {
        if n.is_finite() {
            Value::Number(n)
        } else if n.is_nan() {
            Value::Error(SpError::num())
        } else {
            Value::Error(SpError::with(ErrCode::Num, "overflow"))
        }
    }

    pub fn text(s: impl Into<String>) -> Value {
        Value::Text(s.into())
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Value::Error(_))
    }

    pub fn is_blank(&self) -> bool {
        matches!(self, Value::Blank)
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_))
    }

    pub fn as_error(&self) -> Option<SpError> {
        match self {
            Value::Error(e) => Some(*e),
            _ => None,
        }
    }

    /// Numeric coercion used by arithmetic, SUM-like direct arguments and the
    /// comparison rank builder.
    pub fn to_number(&self) -> Result<f64, SpError> {
        match self {
            Value::Blank => Ok(0.0),
            Value::Number(n) => Ok(*n),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::Text(s) => parse_number_text(s).ok_or_else(SpError::value),
            Value::Error(e) => Err(*e),
        }
    }

    /// Logical coercion used by AND/OR/NOT/IF conditions.
    pub fn to_bool(&self) -> Result<bool, SpError> {
        match self {
            Value::Blank => Ok(false),
            Value::Number(n) => Ok(*n != 0.0),
            Value::Bool(b) => Ok(*b),
            Value::Text(s) => {
                if s.eq_ignore_ascii_case("true") {
                    Ok(true)
                } else if s.eq_ignore_ascii_case("false") {
                    Ok(false)
                } else {
                    Err(SpError::value())
                }
            }
            Value::Error(e) => Err(*e),
        }
    }

    /// Text coercion used by `&` and text functions.
    pub fn to_text(&self) -> Result<String, SpError> {
        match self {
            Value::Blank => Ok(String::new()),
            Value::Number(n) => Ok(format_general(*n)),
            Value::Bool(b) => Ok(if *b { "TRUE".into() } else { "FALSE".into() }),
            Value::Text(s) => Ok(s.clone()),
            Value::Error(e) => Err(*e),
        }
    }

    /// What the CLI prints for a cell holding this value.
    pub fn display(&self) -> String {
        match self {
            Value::Blank => String::new(),
            Value::Number(n) => format_general(*n),
            Value::Text(s) => s.clone(),
            Value::Bool(true) => "TRUE".into(),
            Value::Bool(false) => "FALSE".into(),
            Value::Error(e) => e.code.literal().into(),
        }
    }
}

/// Parse text the way Excel's implicit numeric conversion does: surrounding
/// whitespace is ignored, thousands separators are not, and a lone sign is not
/// a number. `1e3` is accepted; `0x10` is not.
pub fn parse_number_text(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    // Rust's f64 parser accepts "inf"/"NaN", which Excel does not.
    let b = t.as_bytes();
    let mut i = 0;
    if b[0] == b'+' || b[0] == b'-' {
        i = 1;
    }
    if i >= b.len() {
        return None;
    }
    let mut saw_digit = false;
    while i < b.len() && b[i].is_ascii_digit() {
        saw_digit = true;
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            saw_digit = true;
            i += 1;
        }
    }
    if !saw_digit {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let mut exp_digit = false;
        while i < b.len() && b[i].is_ascii_digit() {
            exp_digit = true;
            i += 1;
        }
        if !exp_digit {
            return None;
        }
    }
    if i != b.len() {
        return None;
    }
    t.parse::<f64>().ok()
}

/// Excel "General" number rendering: integers print without a decimal point,
/// magnitudes >= 1e11 or < 1e-4 switch to scientific notation, and everything
/// else prints (up to) 15 significant digits with trailing zeros trimmed.
/// The result is a display string only; conformance compares numerically.
pub fn format_general(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if x.is_nan() {
        return "#NUM!".into();
    }
    if x.is_infinite() {
        return if x < 0.0 {
            "-1.79769313486232E+308".into()
        } else {
            "1.79769313486232E+308".into()
        };
    }
    let ax = x.abs();
    if ax >= 1e11 || ax < 1e-4 {
        let raw = format!("{:.14e}", x); // 15 significant digits
        let (mantissa, exp) = raw.split_once('e').expect("{}e{}");
        let mut mant = mantissa
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        if mant.is_empty() || mant == "-" {
            mant.push('0');
        }
        let exp: i32 = exp.parse().expect("parsed exponent");
        format!(
            "{}E{}{:02}",
            mant,
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    } else if ax < 1e15 && x.fract() == 0.0 {
        format!("{:.0}", x)
    } else {
        let mut s = format!("{:.15}", x);
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
        s
    }
}

/// Type rank for mixed-type comparisons: Excel sorts numbers below text and
/// text below booleans, with blanks behaving as 0 / "" depending on the peer.
fn rank(v: &Value) -> u8 {
    match v {
        Value::Blank => 0,
        Value::Number(_) => 1,
        Value::Text(_) => 2,
        Value::Bool(_) => 3,
        Value::Error(_) => 4,
    }
}

/// Compare two scalars with Excel semantics. Errors are not comparable and are
/// propagated by the caller before reaching here.
pub fn compare(a: &Value, b: &Value) -> Ordering {
    // Normalise blanks against the peer's type so blank=0 and blank="" hold.
    let a_adj;
    let b_adj;
    let (a, b) = match (a, b) {
        (Value::Blank, Value::Blank) => (&Value::Number(0.0), &Value::Number(0.0)),
        (Value::Blank, other) => match rank(other) {
            1 => {
                a_adj = Value::Number(0.0);
                (&a_adj, b)
            }
            2 => {
                a_adj = Value::Text(String::new());
                (&a_adj, b)
            }
            _ => {
                a_adj = Value::Bool(false);
                (&a_adj, b)
            }
        },
        (other, Value::Blank) => match rank(other) {
            1 => {
                b_adj = Value::Number(0.0);
                (a, &b_adj)
            }
            2 => {
                b_adj = Value::Text(String::new());
                (a, &b_adj)
            }
            _ => {
                b_adj = Value::Bool(false);
                (a, &b_adj)
            }
        },
        _ => (a, b),
    };
    let ra = rank(a);
    let rb = rank(b);
    if ra != rb {
        return ra.cmp(&rb);
    }
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Value::Text(x), Value::Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        _ => Ordering::Equal,
    }
}

/// Two-dimensional value block produced by evaluating a range reference or an
/// array-returning function. Row-major storage keeps INDEX/MATCH cheap.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<Value>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, cells: Vec<Value>) -> Matrix {
        debug_assert_eq!(rows * cols, cells.len());
        Matrix { rows, cols, cells }
    }

    pub fn single(v: Value) -> Matrix {
        Matrix {
            rows: 1,
            cols: 1,
            cells: vec![v],
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Value {
        self.cells[row * self.cols + col].clone()
    }

    pub fn is_scalar(&self) -> bool {
        self.rows == 1 && self.cols == 1
    }

    pub fn scalar_value(&self) -> Option<Value> {
        if self.is_scalar() {
            Some(self.cells[0].clone())
        } else {
            None
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Value> {
        self.cells.iter()
    }
}

/// Result of evaluating an expression: either a scalar or a block. Functions
/// decide what they accept; `scalarize` implements Excel's implicit
/// single-cell-range-to-scalar rule.
#[derive(Debug, Clone, PartialEq)]
pub enum Eval {
    Value(Value),
    Matrix(Matrix),
}

impl Eval {
    pub fn scalarize(self) -> Result<Value, SpError> {
        match self {
            Eval::Value(v) => Ok(v),
            Eval::Matrix(m) => m.scalar_value().ok_or_else(SpError::value),
        }
    }

    pub fn as_value(&self) -> Option<&Value> {
        match self {
            Eval::Value(v) => Some(v),
            Eval::Matrix(m) => m.cells.first(),
        }
    }

    /// Flatten to values; single values become a one-element vec.
    pub fn flatten(&self) -> Vec<Value> {
        match self {
            Eval::Value(v) => vec![v.clone()],
            Eval::Matrix(m) => m.cells.clone(),
        }
    }

    pub fn is_matrix(&self) -> bool {
        matches!(self, Eval::Matrix(m) if !m.is_scalar())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_coerces_to_zero_one_false_and_empty() {
        assert_eq!(Value::Blank.to_number().unwrap(), 0.0);
        assert!(!Value::Blank.to_bool().unwrap());
        assert_eq!(Value::Blank.to_text().unwrap(), "");
    }

    #[test]
    fn bool_coerces_both_ways() {
        assert_eq!(Value::Bool(true).to_number().unwrap(), 1.0);
        assert_eq!(Value::Bool(false).to_number().unwrap(), 0.0);
        assert!(Value::Number(0.5).to_bool().unwrap());
        assert!(!Value::Number(0.0).to_bool().unwrap());
        assert!(Value::text("TRUE").to_bool().unwrap());
        assert!(Value::text(" false ").to_bool().is_err());
    }

    #[test]
    fn numeric_text_parses_like_excel() {
        assert_eq!(parse_number_text(" 42 "), Some(42.0));
        assert_eq!(parse_number_text("+1.5"), Some(1.5));
        assert_eq!(parse_number_text("1e3"), Some(1000.0));
        assert_eq!(parse_number_text("1E-3"), Some(0.001));
        assert_eq!(parse_number_text("-.5"), Some(-0.5));
        assert_eq!(parse_number_text("inf"), None);
        assert_eq!(parse_number_text("NaN"), None);
        assert_eq!(parse_number_text("1,000"), None);
        assert_eq!(parse_number_text("1e"), None);
        assert_eq!(parse_number_text("-"), None);
        assert_eq!(parse_number_text(""), None);
    }

    #[test]
    fn general_format_matches_excel_common_cases() {
        assert_eq!(format_general(0.0), "0");
        assert_eq!(format_general(42.0), "42");
        assert_eq!(format_general(-7.0), "-7");
        assert_eq!(format_general(1.5), "1.5");
        assert_eq!(format_general(0.1 + 0.2), "0.3");
        assert_eq!(format_general(100000000000.0), "1E+11");
        assert_eq!(format_general(0.00001), "1E-05");
        assert_eq!(format_general(0.0001), "0.0001");
        assert_eq!(format_general(1.0 / 3.0), "0.333333333333333");
    }

    #[test]
    fn comparison_orders_types_and_ignores_text_case() {
        assert_eq!(
            compare(&Value::Number(1.0), &Value::text("1")),
            Ordering::Less
        );
        assert_eq!(
            compare(&Value::text("abc"), &Value::text("ABC")),
            Ordering::Equal
        );
        assert_eq!(
            compare(&Value::Bool(false), &Value::Bool(true)),
            Ordering::Less
        );
        assert_eq!(compare(&Value::Blank, &Value::Number(0.0)), Ordering::Equal);
        assert_eq!(compare(&Value::Blank, &Value::text("")), Ordering::Equal);
        assert_eq!(
            compare(&Value::text("b"), &Value::text("a")),
            Ordering::Greater
        );
    }

    #[test]
    fn matrix_scalar_rules() {
        let m = Matrix::new(
            2,
            2,
            vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Number(3.0),
                Value::Number(4.0),
            ],
        );
        assert_eq!(m.get(1, 0), Value::Number(3.0));
        assert!(Eval::Matrix(m.clone()).scalarize().is_err());
        assert_eq!(
            Eval::Matrix(Matrix::single(Value::Number(9.0)))
                .scalarize()
                .unwrap(),
            Value::Number(9.0)
        );
        assert_eq!(Eval::Matrix(m).flatten().len(), 4);
    }
}

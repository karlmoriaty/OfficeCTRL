// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Tree-walking evaluator. Values come from a `SheetAccess` snapshot, never from
// the workbook writer, so the same engine can be used to cross-check any
// producer of cell values.
//
// Lazy evaluation is modelled explicitly for the handful of functions where
// Excel short-circuits (IF, IFERROR, IFNA, IFS, SWITCH); everything else
// evaluates arguments eagerly, as Excel does.

use crate::error::SpError;
use crate::functions::{self, Arg, CellPos, Ctx};
use crate::lexer;
use crate::parser::{self, BinOp, Expr};
use crate::sheet::SheetAccess;
use crate::value::{compare, Eval, Matrix, Value};
use std::cmp::Ordering;

/// Failure modes of one formula evaluation. Syntax problems are reported
/// separately from spreadsheet error values so the CLI can exit with a clear
/// diagnostic instead of printing a cell value.
#[derive(Debug, Clone, PartialEq)]
pub enum FormulaError {
    Syntax(String),
    Value(SpError),
}

impl From<SpError> for FormulaError {
    fn from(e: SpError) -> FormulaError {
        FormulaError::Value(e)
    }
}

impl std::fmt::Display for FormulaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormulaError::Syntax(s) => write!(f, "syntax error: {s}"),
            FormulaError::Value(e) => write!(f, "{e}"),
        }
    }
}

/// Parse and evaluate one formula against a sheet snapshot.
pub fn eval_text(
    text: &str,
    sheet: &dyn SheetAccess,
    default_sheet: Option<&str>,
) -> Result<Value, FormulaError> {
    let ast = parser::parse_formula(text).map_err(|e| FormulaError::Syntax(e.message))?;
    let ev = Evaluator {
        sheet,
        default_sheet: default_sheet.map(|s| s.to_string()),
    };
    Ok(ev.eval_scalar(&ast))
}

/// Evaluate a formula and return the raw shape (matrix for ranges), for the
/// CLI's `--json` output and for functions that need the block.
pub fn eval_text_shape(
    text: &str,
    sheet: &dyn SheetAccess,
    default_sheet: Option<&str>,
) -> Result<Eval, FormulaError> {
    let ast = parser::parse_formula(text).map_err(|e| FormulaError::Syntax(e.message))?;
    let ev = Evaluator {
        sheet,
        default_sheet: default_sheet.map(|s| s.to_string()),
    };
    Ok(ev.eval_expr(&ast))
}

pub struct Evaluator<'a> {
    sheet: &'a dyn SheetAccess,
    default_sheet: Option<String>,
}

/// Guard against pathological nesting depth so a hostile formula cannot blow
/// the stack; 512 is far beyond any real spreadsheet formula.
const MAX_DEPTH: usize = 512;

impl<'a> Evaluator<'a> {
    pub fn new(sheet: &'a dyn SheetAccess, default_sheet: Option<&str>) -> Evaluator<'a> {
        Evaluator {
            sheet,
            default_sheet: default_sheet.map(|s| s.to_string()),
        }
    }

    pub fn eval_scalar(&self, e: &Expr) -> Value {
        let r = self.eval_inner(e, 0);
        match r {
            Eval::Value(v) => v,
            Eval::Matrix(m) => match m.scalar_value() {
                Some(v) => v,
                None => Value::Error(SpError::with(
                    crate::error::ErrCode::Value,
                    "array in scalar context",
                )),
            },
        }
    }

    pub fn eval_expr(&self, e: &Expr) -> Eval {
        self.eval_inner(e, 0)
    }

    fn eval_inner(&self, e: &Expr, depth: usize) -> Eval {
        if depth > MAX_DEPTH {
            return Eval::Value(Value::Error(SpError::with(
                crate::error::ErrCode::Value,
                "formula nesting too deep",
            )));
        }
        match e {
            Expr::Num(n) => Eval::Value(Value::number(*n)),
            Expr::Text(s) => Eval::Value(Value::Text(s.clone())),
            Expr::Bool(b) => Eval::Value(Value::Bool(*b)),
            Expr::ErrorLit(err) => Eval::Value(Value::Error(*err)),
            Expr::Name(_) => Eval::Value(Value::Error(SpError::name())),
            Expr::Ref { sheet, row, col } => {
                let resolved = match self.resolve_sheet(sheet.as_deref()) {
                    Ok(s) => s,
                    Err(err) => return Eval::Value(Value::Error(err)),
                };
                Eval::Value(self.sheet.cell(resolved.as_deref(), *row, *col))
            }
            Expr::Range {
                sheet,
                r1,
                c1,
                r2,
                c2,
            } => {
                let resolved = match self.resolve_sheet(sheet.as_deref()) {
                    Ok(s) => s,
                    Err(err) => return Eval::Value(Value::Error(err)),
                };
                let rows = (*r2 - *r1 + 1) as usize;
                let cols = (*c2 - *c1 + 1) as usize;
                if rows.saturating_mul(cols) > 4_000_000 {
                    return Eval::Value(Value::Error(SpError::with(
                        crate::error::ErrCode::Num,
                        "range too large",
                    )));
                }
                let mut cells = Vec::with_capacity(rows * cols);
                for r in *r1..=*r2 {
                    for c in *c1..=*c2 {
                        cells.push(self.sheet.cell(resolved.as_deref(), r, c));
                    }
                }
                Eval::Matrix(Matrix::new(rows, cols, cells))
            }
            Expr::Unary { negate, expr } => {
                let inner = self.eval_inner(expr, depth + 1);
                match inner.scalarize() {
                    Err(err) => Eval::Value(Value::Error(err)),
                    Ok(v) => match v.to_number() {
                        Err(err) => Eval::Value(Value::Error(err)),
                        Ok(n) => Eval::Value(Value::number(if *negate { -n } else { n })),
                    },
                }
            }
            Expr::Percent(inner) => {
                let v = self.eval_inner(inner, depth + 1);
                match v.scalarize().and_then(|v| v.to_number()) {
                    Ok(n) => Eval::Value(Value::number(n / 100.0)),
                    Err(err) => Eval::Value(Value::Error(err)),
                }
            }
            Expr::Binary { op, left, right } => {
                let l = self.eval_inner(left, depth + 1);
                let r = self.eval_inner(right, depth + 1);
                Eval::Value(self.binary(*op, l, r))
            }
            Expr::Func { name, args } => self.eval_func(name, args, depth),
        }
    }

    fn resolve_sheet(&self, requested: Option<&str>) -> Result<Option<String>, SpError> {
        match requested {
            None => Ok(self.default_sheet.clone()),
            Some(name) => {
                if self.sheet.has_sheet(name) {
                    Ok(Some(name.to_string()))
                } else {
                    Err(SpError::reference())
                }
            }
        }
    }

    fn binary(&self, op: BinOp, l: Eval, r: Eval) -> Value {
        // Comparators and concatenation accept blocks through scalarization.
        let ls = match l.scalarize() {
            Ok(v) => v,
            Err(err) => return Value::Error(err),
        };
        if let Value::Error(err) = ls {
            return Value::Error(err);
        }
        let rs = match r.scalarize() {
            Ok(v) => v,
            Err(err) => return Value::Error(err),
        };
        if let Value::Error(err) = rs {
            return Value::Error(err);
        }
        match op {
            BinOp::Concat => match (ls.to_text(), rs.to_text()) {
                (Ok(a), Ok(b)) => Value::Text(format!("{a}{b}")),
                (Err(err), _) | (_, Err(err)) => Value::Error(err),
            },
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
                let ord = compare(&ls, &rs);
                let b = match op {
                    BinOp::Eq => ord == Ordering::Equal,
                    BinOp::Ne => ord != Ordering::Equal,
                    BinOp::Lt => ord == Ordering::Less,
                    BinOp::Gt => ord == Ordering::Greater,
                    BinOp::Le => ord != Ordering::Greater,
                    BinOp::Ge => ord != Ordering::Less,
                    _ => unreachable!(),
                };
                Value::Bool(b)
            }
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow => {
                let a = match ls.to_number() {
                    Ok(v) => v,
                    Err(err) => return Value::Error(err),
                };
                let b = match rs.to_number() {
                    Ok(v) => v,
                    Err(err) => return Value::Error(err),
                };
                let out = match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => {
                        if b == 0.0 {
                            return Value::Error(SpError::div0());
                        }
                        a / b
                    }
                    BinOp::Pow => {
                        if a == 0.0 && b == 0.0 {
                            return Value::Error(SpError::num());
                        }
                        if a < 0.0 && b.fract() != 0.0 {
                            return Value::Error(SpError::num());
                        }
                        a.powf(b)
                    }
                    _ => unreachable!(),
                };
                Value::number(out)
            }
        }
    }

    fn eval_func(&self, name: &str, args: &[Expr], depth: usize) -> Eval {
        // Short-circuit forms must see unevaluated arguments.
        match name {
            "IF" => return self.eval_if(args, depth),
            "IFERROR" => return self.eval_iferror(args, depth),
            "IFNA" => return self.eval_ifna(args, depth),
            "IFS" => return self.eval_ifs(args, depth),
            "SWITCH" => return self.eval_switch(args, depth),
            _ => {}
        }
        let mut evaluated = Vec::with_capacity(args.len());
        for a in args {
            let origin = match a {
                Expr::Ref { row, col, .. } => Some(CellPos {
                    row: *row,
                    col: *col,
                }),
                _ => None,
            };
            let from_ref = matches!(a, Expr::Ref { .. } | Expr::Range { .. });
            evaluated.push(Arg {
                eval: self.eval_inner(a, depth + 1),
                origin,
                from_ref,
            });
        }
        let ctx = Ctx {
            default_sheet: self.default_sheet.as_deref(),
        };
        match functions::call(name, &evaluated, &ctx) {
            Some(Ok(v)) => Eval::Value(v),
            Some(Err(err)) => Eval::Value(Value::Error(err)),
            None => Eval::Value(Value::Error(SpError::name())),
        }
    }

    fn eval_if(&self, args: &[Expr], depth: usize) -> Eval {
        if args.len() < 2 || args.len() > 3 {
            return Eval::Value(Value::Error(SpError::value()));
        }
        let cond = self.eval_inner(&args[0], depth + 1).scalarize();
        match cond {
            Err(err) => Eval::Value(Value::Error(err)),
            Ok(v) => match v.to_bool() {
                Err(err) => Eval::Value(Value::Error(err)),
                Ok(true) => self.eval_inner(&args[1], depth + 1),
                Ok(false) => match args.get(2) {
                    Some(branch) => self.eval_inner(branch, depth + 1),
                    None => Eval::Value(Value::Bool(false)),
                },
            },
        }
    }

    fn eval_iferror(&self, args: &[Expr], depth: usize) -> Eval {
        if args.len() != 2 {
            return Eval::Value(Value::Error(SpError::value()));
        }
        let first = self.eval_inner(&args[0], depth + 1);
        if matches!(first.as_value(), Some(Value::Error(_))) {
            self.eval_inner(&args[1], depth + 1)
        } else {
            first
        }
    }

    fn eval_ifna(&self, args: &[Expr], depth: usize) -> Eval {
        if args.len() != 2 {
            return Eval::Value(Value::Error(SpError::value()));
        }
        let first = self.eval_inner(&args[0], depth + 1);
        match first.as_value() {
            Some(Value::Error(e)) if e.code == crate::error::ErrCode::NA => {
                self.eval_inner(&args[1], depth + 1)
            }
            _ => first,
        }
    }

    fn eval_ifs(&self, args: &[Expr], depth: usize) -> Eval {
        if args.is_empty() || args.len() % 2 != 0 {
            return Eval::Value(Value::Error(SpError::value()));
        }
        let mut i = 0;
        while i + 1 < args.len() {
            let cond = self.eval_inner(&args[i], depth + 1).scalarize();
            let truthy = match cond {
                Err(err) => return Eval::Value(Value::Error(err)),
                Ok(v) => match v.to_bool() {
                    Ok(b) => b,
                    Err(err) => return Eval::Value(Value::Error(err)),
                },
            };
            if truthy {
                return self.eval_inner(&args[i + 1], depth + 1);
            }
            i += 2;
        }
        Eval::Value(Value::Error(SpError::na()))
    }

    fn eval_switch(&self, args: &[Expr], depth: usize) -> Eval {
        if args.len() < 3 {
            return Eval::Value(Value::Error(SpError::value()));
        }
        let target = match self.eval_inner(&args[0], depth + 1).scalarize() {
            Ok(v) => v,
            Err(err) => return Eval::Value(Value::Error(err)),
        };
        let mut i = 1;
        while i + 1 < args.len() {
            let case = match self.eval_inner(&args[i], depth + 1).scalarize() {
                Ok(v) => v,
                Err(err) => return Eval::Value(Value::Error(err)),
            };
            if compare(&target, &case) == Ordering::Equal {
                return self.eval_inner(&args[i + 1], depth + 1);
            }
            i += 2;
        }
        // Trailing odd argument is the default branch.
        if i < args.len() {
            self.eval_inner(&args[i], depth + 1)
        } else {
            Eval::Value(Value::Error(SpError::na()))
        }
    }
}

/// Convenience wrapper kept so `lexer` stays a private implementation detail of
/// the module while still being reachable from the CLI's syntax diagnostics.
pub fn tokens_of(input: &str) -> Result<Vec<lexer::Tok>, String> {
    lexer::tokenize(input).map_err(|e| format!("{} at offset {}", e.message, e.pos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;

    fn wb() -> crate::sheet::Workbook {
        let mut w = crate::sheet::Workbook::new();
        w.add_sheet("Sheet1");
        w.add_sheet("Data");
        for i in 1..=10u32 {
            w.set("Sheet1", i, 1, Value::Number(i as f64));
        }
        w.set("Sheet1", 1, 2, Value::text("apple"));
        w.set("Sheet1", 2, 2, Value::text("banana"));
        w.set("Sheet1", 3, 2, Value::text(""));
        w.set("Data", 1, 1, Value::Number(99.0));
        w
    }

    fn ev(formula: &str) -> Value {
        let w = wb();
        eval_text(formula, &w, Some("Sheet1")).expect("evaluates")
    }

    fn num(n: f64) -> Value {
        Value::Number(n)
    }

    #[test]
    fn precedence_matches_excel() {
        assert_eq!(ev("=1+2*3"), num(7.0));
        assert_eq!(ev("=(1+2)*3"), num(9.0));
        assert_eq!(ev("=-2^2"), num(4.0));
        assert_eq!(ev("=0-2^2"), num(-4.0));
        assert_eq!(ev("=2^3^2"), num(512.0));
        assert_eq!(ev("=2^-1"), num(0.5));
        assert_eq!(ev("=50%"), num(0.5));
        assert_eq!(ev("=200%%"), num(0.02));
        assert_eq!(ev("=1+1"), num(2.0));
    }

    #[test]
    fn arithmetic_coercion() {
        assert_eq!(ev(r#"="3"+4"#), num(7.0));
        assert_eq!(ev("=TRUE+1"), num(2.0));
        assert_eq!(ev("=A11+5"), num(5.0)); // blank cell
        assert_eq!(ev(r#"="abc"+1"#), Value::Error(SpError::value()));
    }

    #[test]
    fn errors_propagate() {
        assert_eq!(ev("=1/0"), Value::Error(SpError::div0()));
        assert_eq!(ev("=0/0"), Value::Error(SpError::div0()));
        assert_eq!(ev("=0^0"), Value::Error(SpError::num()));
        assert_eq!(ev("=(-8)^(1/3)"), Value::Error(SpError::num()));
        assert_eq!(ev("=#N/A+1"), Value::Error(SpError::na()));
    }

    #[test]
    fn comparisons_and_concat() {
        assert_eq!(ev(r#"="a"="A""#), Value::Bool(true));
        assert_eq!(ev("=1<2"), Value::Bool(true));
        assert_eq!(ev("=2<=2"), Value::Bool(true));
        assert_eq!(ev("=2<>2"), Value::Bool(false));
        assert_eq!(ev(r#"=1&"x""#), Value::text("1x"));
        assert_eq!(ev(r#"="ab"&"cd""#), Value::text("abcd"));
        assert_eq!(ev("=1=TRUE"), Value::Bool(false)); // text/logical never equals a number
    }

    #[test]
    fn references_and_ranges() {
        assert_eq!(ev("=A1"), num(1.0));
        assert!(matches!(ev("=A1:A3"), Value::Error(e) if e.code == crate::error::ErrCode::Value));
        assert_eq!(ev("=SUM(A1:A10)"), num(55.0));
        assert_eq!(ev("=Data!A1"), num(99.0));
        assert_eq!(ev("=Missing!A1"), Value::Error(SpError::reference()));
        assert_eq!(ev("=Sheet1!A2+Data!A1"), num(101.0));
    }

    #[test]
    fn lazy_branch_forms() {
        assert_eq!(ev("=IF(TRUE,1,1/0)"), num(1.0));
        assert_eq!(ev("=IF(FALSE,1/0,2)"), num(2.0));
        assert_eq!(ev("=IF(FALSE,1)"), Value::Bool(false));
        assert_eq!(ev("=IFERROR(1/0,42)"), num(42.0));
        assert_eq!(ev("=IFERROR(7,42)"), num(7.0));
        assert_eq!(ev("=IFNA(#N/A,5)"), num(5.0));
        assert_eq!(ev("=IFNA(1/0,5)"), Value::Error(SpError::div0()));
        assert_eq!(ev("=IFS(FALSE,1,TRUE,2)"), num(2.0));
        assert_eq!(ev("=IFS(FALSE,1)"), Value::Error(SpError::na()));
        assert_eq!(ev(r#"=SWITCH(2,1,"a",2,"b","z")"#), Value::text("b"));
        assert_eq!(ev(r#"=SWITCH(9,1,"a",2,"b","z")"#), Value::text("z"));
    }

    #[test]
    fn unknown_function_and_name() {
        assert_eq!(ev("=NOPE(1)"), Value::Error(SpError::name()));
        assert_eq!(ev("=NotAName"), Value::Error(SpError::name()));
    }

    #[test]
    fn syntax_errors_are_distinct_from_values() {
        let w = wb();
        assert!(matches!(
            eval_text("=1+", &w, Some("Sheet1")),
            Err(FormulaError::Syntax(_))
        ));
        assert!(matches!(
            eval_text("=", &w, Some("Sheet1")),
            Err(FormulaError::Syntax(_))
        ));
    }

    #[test]
    fn shapes_are_preserved() {
        let w = wb();
        let e = eval_text_shape("=A1:A3", &w, Some("Sheet1")).unwrap();
        match e {
            Eval::Matrix(m) => {
                assert_eq!(m.rows, 3);
                assert_eq!(m.cols, 1);
            }
            other => panic!("expected matrix, got {other:?}"),
        }
    }
}

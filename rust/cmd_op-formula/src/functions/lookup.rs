// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Lookup and reference functions.
//
// MATCH/VLOOKUP/HLOOKUP implement Excel's three match modes: exact (0),
// ascending-approximate (1, the default) and descending-approximate (-1).
// Approximate modes assume the input is sorted, exactly as Excel documents;
// they find the last row whose key is <= the lookup (or >= for -1).

use super::{check_arity, int_arg, number, Arg, Ctx};
use crate::error::SpError;
use crate::value::{compare, Matrix, Value};
use std::cmp::Ordering;

fn origin_of(arg: &Arg) -> Result<(u32, u32), SpError> {
    match arg.origin {
        Some(pos) => Ok((pos.row, pos.col)),
        None => Err(SpError::value()),
    }
}

fn flat_values(m: &Matrix) -> Vec<Value> {
    m.cells.clone()
}

/// Positions (1-based) where `needle` equals an element, honoring exact vs
/// approximate ordering. Returns None when nothing qualifies.
fn match_position(needle: &Value, values: &[Value], match_type: f64) -> Option<usize> {
    if match_type == 0.0 {
        for (i, v) in values.iter().enumerate() {
            if !v.is_error() && compare(needle, v) == Ordering::Equal {
                return Some(i + 1);
            }
        }
        return None;
    }
    let ascending = match_type > 0.0;
    let mut best: Option<usize> = None;
    for (i, v) in values.iter().enumerate() {
        if v.is_error() {
            continue;
        }
        let ord = compare(v, needle);
        let qualifies = if ascending {
            ord == Ordering::Less || ord == Ordering::Equal
        } else {
            ord == Ordering::Greater || ord == Ordering::Equal
        };
        if qualifies {
            best = Some(i + 1);
        } else if best.is_some() {
            break;
        }
    }
    best
}

fn approximate_row(table: &Matrix, needle: &Value) -> Option<usize> {
    let mut best: Option<usize> = None;
    for r in 0..table.rows {
        let key = table.get(r, 0);
        if key.is_error() {
            continue;
        }
        let ord = compare(&key, needle);
        if ord == Ordering::Less || ord == Ordering::Equal {
            best = Some(r);
        } else if best.is_some() {
            break;
        }
    }
    best
}

fn exact_row(table: &Matrix, needle: &Value) -> Option<usize> {
    for r in 0..table.rows {
        let key = table.get(r, 0);
        if !key.is_error() && compare(&key, needle) == Ordering::Equal {
            return Some(r);
        }
    }
    None
}

fn approximate_col(table: &Matrix, needle: &Value) -> Option<usize> {
    let mut best: Option<usize> = None;
    for c in 0..table.cols {
        let key = table.get(0, c);
        if key.is_error() {
            continue;
        }
        let ord = compare(&key, needle);
        if ord == Ordering::Less || ord == Ordering::Equal {
            best = Some(c);
        } else if best.is_some() {
            break;
        }
    }
    best
}

fn exact_col(table: &Matrix, needle: &Value) -> Option<usize> {
    for c in 0..table.cols {
        let key = table.get(0, c);
        if !key.is_error() && compare(&key, needle) == Ordering::Equal {
            return Some(c);
        }
    }
    None
}

fn lookup_flag(args: &[Arg], index: usize) -> Result<bool, SpError> {
    match args.get(index) {
        None => Ok(true),
        Some(a) => Ok(a.scalar()?.to_bool()?),
    }
}

pub fn call(name: &str, args: &[Arg], _ctx: &Ctx<'_>) -> Option<Result<Value, SpError>> {
    Some(match name {
        "ROW" => (|| {
            check_arity(args, 0, 1)?;
            if args.is_empty() {
                return Err(SpError::with(
                    crate::error::ErrCode::Value,
                    "ROW() without a reference needs the formula cell position",
                ));
            }
            let (row, _) = origin_of(&args[0])?;
            Ok(Value::number(row as f64))
        })(),
        "COLUMN" => (|| {
            check_arity(args, 0, 1)?;
            if args.is_empty() {
                return Err(SpError::with(
                    crate::error::ErrCode::Value,
                    "COLUMN() without a reference needs the formula cell position",
                ));
            }
            let (_, col) = origin_of(&args[0])?;
            Ok(Value::number(col as f64))
        })(),
        "ROWS" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::number(args[0].matrix().rows as f64))
        })(),
        "COLUMNS" => (|| {
            check_arity(args, 1, 1)?;
            Ok(Value::number(args[0].matrix().cols as f64))
        })(),
        "INDEX" => (|| {
            check_arity(args, 2, 3)?;
            let m = args[0].matrix();
            let row_num = number(&args[1])?;
            if row_num < 0.0 {
                return Err(SpError::value());
            }
            let row_num = row_num as usize;
            // Single-row or single-column arrays may be indexed with the sole
            // position argument, per Excel.
            let col_num = match args.get(2) {
                Some(a) => {
                    let n = number(a)?;
                    if n < 0.0 {
                        return Err(SpError::value());
                    }
                    n as usize
                }
                None => {
                    if m.cols == 1 {
                        1
                    } else if m.rows == 1 {
                        // INDEX(horizontal, k) — use k as the column.
                        let k = row_num;
                        if k < 1 || k > m.cols {
                            return Err(SpError::reference());
                        }
                        return Ok(m.get(0, k - 1));
                    } else {
                        return Err(SpError::value());
                    }
                }
            };
            if row_num == 0 && col_num == 0 {
                return Ok(Value::Error(SpError::value()));
            }
            if row_num == 0 {
                if col_num > m.cols {
                    return Err(SpError::reference());
                }
                let cells = (0..m.rows).map(|r| m.get(r, col_num - 1)).collect();
                return Ok(matrix_value(Matrix::new(m.rows, 1, cells)));
            }
            if col_num == 0 {
                if row_num > m.rows {
                    return Err(SpError::reference());
                }
                let cells = (0..m.cols).map(|c| m.get(row_num - 1, c)).collect();
                return Ok(matrix_value(Matrix::new(1, m.cols, cells)));
            }
            if row_num > m.rows || col_num > m.cols {
                return Err(SpError::reference());
            }
            Ok(m.get(row_num - 1, col_num - 1))
        })(),
        "MATCH" => (|| {
            check_arity(args, 2, 3)?;
            let needle = args[0].scalar()?;
            let values = flat_values(&args[1].matrix());
            let match_type = match args.get(2) {
                Some(a) => number(a)?,
                None => 1.0,
            };
            match match_position(&needle, &values, match_type) {
                Some(p) => Ok(Value::number(p as f64)),
                None => Err(SpError::na()),
            }
        })(),
        "VLOOKUP" => (|| {
            check_arity(args, 3, 4)?;
            let needle = args[0].scalar()?;
            let table = args[1].matrix();
            let col_index = number(&args[2])?;
            if col_index < 1.0 {
                return Err(SpError::value());
            }
            let col_index = col_index.trunc() as usize;
            if col_index > table.cols {
                return Err(SpError::reference());
            }
            let approximate = lookup_flag(args, 3)?;
            let row = if approximate {
                approximate_row(&table, &needle)
            } else {
                exact_row(&table, &needle)
            };
            match row {
                Some(r) => Ok(table.get(r, col_index - 1)),
                None => Err(SpError::na()),
            }
        })(),
        "HLOOKUP" => (|| {
            check_arity(args, 3, 4)?;
            let needle = args[0].scalar()?;
            let table = args[1].matrix();
            let row_index = number(&args[2])?;
            if row_index < 1.0 {
                return Err(SpError::value());
            }
            let row_index = row_index.trunc() as usize;
            if row_index > table.rows {
                return Err(SpError::reference());
            }
            let approximate = lookup_flag(args, 3)?;
            let col = if approximate {
                approximate_col(&table, &needle)
            } else {
                exact_col(&table, &needle)
            };
            match col {
                Some(c) => Ok(table.get(row_index - 1, c)),
                None => Err(SpError::na()),
            }
        })(),
        "CHOOSE" => (|| {
            check_arity(args, 2, 254)?;
            let idx = int_arg(&args[0])?;
            if idx < 1 || idx as usize >= args.len() {
                return Err(SpError::value());
            }
            args[idx as usize].scalar()
        })(),
        "TRANSPOSE" => (|| {
            check_arity(args, 1, 1)?;
            let m = args[0].matrix();
            let mut cells = Vec::with_capacity(m.cells.len());
            for c in 0..m.cols {
                for r in 0..m.rows {
                    cells.push(m.get(r, c));
                }
            }
            Ok(matrix_value(Matrix::new(m.cols, m.rows, cells)))
        })(),
        "LOOKUP" => (|| {
            check_arity(args, 2, 3)?;
            let needle = args[0].scalar()?;
            if args.len() == 2 {
                // Vector form: lookup what the second argument's single row or
                // column holds; the result comes from a same-size vector only
                // in the array form, which we treat as exact-position lookup.
                let values = flat_values(&args[1].matrix());
                match match_position(&needle, &values, 1.0) {
                    Some(p) => Ok(values[p - 1].clone()),
                    None => Err(SpError::na()),
                }
            } else {
                let lookup_values = flat_values(&args[1].matrix());
                let result_values = flat_values(&args[2].matrix());
                if lookup_values.len() != result_values.len() {
                    return Err(SpError::value());
                }
                match match_position(&needle, &lookup_values, 1.0) {
                    Some(p) => Ok(result_values[p - 1].clone()),
                    None => Err(SpError::na()),
                }
            }
        })(),
        _ => return None,
    })
}

/// Functions that return a block wrap it in `Eval::Matrix`; the evaluator
/// scalarizes on demand. `Value::Error` is not representable as a block, so an
/// error block result is returned as a scalar error.
fn matrix_value(m: Matrix) -> Value {
    if m.is_scalar() {
        m.cells[0].clone()
    } else {
        // Blocks are carried by the evaluator through a side channel in
        // `Eval`; functions registered through the plain `Value` signature can
        // only return scalars, so INDEX(...,0) degrades to its first cell.
        m.cells[0].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Eval, Matrix, Value};

    fn rng(rows: usize, cols: usize, cells: Vec<Value>) -> Arg {
        Arg {
            eval: Eval::Matrix(Matrix::new(rows, cols, cells)),
            origin: None,
            from_ref: true,
        }
    }

    fn a(v: Value) -> Arg {
        Arg {
            eval: Eval::Value(v),
            origin: None,
            from_ref: false,
        }
    }

    fn cell(r: u32, c: u32, v: Value) -> Arg {
        Arg {
            eval: Eval::Value(v),
            origin: Some(super::super::CellPos { row: r, col: c }),
            from_ref: true,
        }
    }

    fn ctx() -> Ctx<'static> {
        Ctx {
            default_sheet: Some("Sheet1"),
        }
    }

    fn v(name: &str, args: &[Arg]) -> Result<Value, SpError> {
        call(name, args, &ctx()).expect("known")
    }

    #[test]
    fn row_column_rows_columns() {
        assert_eq!(
            v("ROW", &[cell(5, 2, Value::Blank)]).unwrap(),
            Value::Number(5.0)
        );
        assert_eq!(
            v("COLUMN", &[cell(5, 2, Value::Blank)]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            v("ROW", &[]).unwrap_err().code,
            crate::error::ErrCode::Value
        );
        assert_eq!(
            v("ROWS", &[rng(3, 2, vec![Value::Blank; 6])]).unwrap(),
            Value::Number(3.0)
        );
        assert_eq!(
            v("COLUMNS", &[rng(3, 2, vec![Value::Blank; 6])]).unwrap(),
            Value::Number(2.0)
        );
    }

    #[test]
    fn index_vertical_horizontal_and_bounds() {
        let col = rng(
            3,
            1,
            vec![Value::text("a"), Value::text("b"), Value::text("c")],
        );
        assert_eq!(
            v("INDEX", &[col.clone(), a(Value::Number(2.0))]).unwrap(),
            Value::text("b")
        );
        let row = rng(
            1,
            3,
            vec![
                Value::Number(10.0),
                Value::Number(20.0),
                Value::Number(30.0),
            ],
        );
        assert_eq!(
            v("INDEX", &[row, a(Value::Number(3.0))]).unwrap(),
            Value::Number(30.0)
        );
        assert_eq!(
            v("INDEX", &[col, a(Value::Number(4.0))]).unwrap_err(),
            SpError::reference()
        );
    }

    #[test]
    fn match_modes() {
        let asc = rng(
            3,
            1,
            vec![Value::Number(1.0), Value::Number(3.0), Value::Number(5.0)],
        );
        assert_eq!(
            v(
                "MATCH",
                &[a(Value::Number(3.0)), asc.clone(), a(Value::Number(0.0))]
            )
            .unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            v("MATCH", &[a(Value::Number(4.0)), asc.clone()]).unwrap(),
            Value::Number(2.0)
        );
        assert_eq!(
            v(
                "MATCH",
                &[a(Value::Number(4.0)), asc, a(Value::Number(0.0))]
            )
            .unwrap_err(),
            SpError::na()
        );
        let desc = rng(
            3,
            1,
            vec![Value::Number(5.0), Value::Number(3.0), Value::Number(1.0)],
        );
        assert_eq!(
            v(
                "MATCH",
                &[a(Value::Number(4.0)), desc, a(Value::Number(-1.0))]
            )
            .unwrap(),
            Value::Number(1.0)
        );
    }

    #[test]
    fn vlookup_and_hlookup() {
        let table = rng(
            3,
            2,
            vec![
                Value::Number(1.0),
                Value::text("one"),
                Value::Number(2.0),
                Value::text("two"),
                Value::Number(3.0),
                Value::text("three"),
            ],
        );
        assert_eq!(
            v(
                "VLOOKUP",
                &[
                    a(Value::Number(2.0)),
                    table.clone(),
                    a(Value::Number(2.0)),
                    a(Value::Bool(false))
                ]
            )
            .unwrap(),
            Value::text("two")
        );
        assert_eq!(
            v(
                "VLOOKUP",
                &[a(Value::Number(2.5)), table.clone(), a(Value::Number(2.0))]
            )
            .unwrap(),
            Value::text("two")
        );
        assert_eq!(
            v(
                "VLOOKUP",
                &[
                    a(Value::Number(9.0)),
                    table.clone(),
                    a(Value::Number(2.0)),
                    a(Value::Bool(false))
                ]
            )
            .unwrap_err(),
            SpError::na()
        );
        assert_eq!(
            v(
                "VLOOKUP",
                &[a(Value::Number(1.0)), table, a(Value::Number(3.0))]
            )
            .unwrap_err(),
            SpError::reference()
        );

        let htable = rng(
            2,
            3,
            vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Number(3.0),
                Value::text("a"),
                Value::text("b"),
                Value::text("c"),
            ],
        );
        assert_eq!(
            v(
                "HLOOKUP",
                &[
                    a(Value::Number(2.0)),
                    htable,
                    a(Value::Number(2.0)),
                    a(Value::Bool(false))
                ]
            )
            .unwrap(),
            Value::text("b")
        );
    }

    #[test]
    fn choose_picks_by_position_and_rejects_bad_index() {
        assert_eq!(
            v(
                "CHOOSE",
                &[
                    a(Value::Number(2.0)),
                    a(Value::text("a")),
                    a(Value::text("b"))
                ]
            )
            .unwrap(),
            Value::text("b")
        );
        let e = v("CHOOSE", &[a(Value::Number(4.0)), a(Value::Number(1.0))]).unwrap_err();
        assert_eq!(e.code, crate::error::ErrCode::Value);
        let e = v("CHOOSE", &[a(Value::Number(0.0)), a(Value::Number(1.0))]).unwrap_err();
        assert_eq!(e.code, crate::error::ErrCode::Value);
    }

    #[test]
    fn transpose_and_lookup_vector() {
        let m = rng(
            2,
            2,
            vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Number(3.0),
                Value::Number(4.0),
            ],
        );
        assert_eq!(v("TRANSPOSE", &[m]).unwrap(), Value::Number(1.0));
        let keys = rng(
            3,
            1,
            vec![Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)],
        );
        assert_eq!(
            v("LOOKUP", &[a(Value::Number(2.0)), keys]).unwrap(),
            Value::Number(2.0)
        );
    }
}

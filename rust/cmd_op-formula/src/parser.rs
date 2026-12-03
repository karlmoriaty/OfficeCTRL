// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Recursive-descent parser producing a small AST.
//
// Precedence, lowest first (Excel's own order):
//
//   = <> < > <= >=
//   &
//   + -
//   * /
//   ^            (right-associative)
//   unary + -    (binds *tighter* than ^, so -2^2 = 4)
//   %            (postfix, highest)
//
// That unary/^ ordering surprises people who expect C semantics; it is pinned
// down by tests because the conformance corpus depends on it.

use crate::error::SpError;
use crate::lexer::{tokenize, LexError, Op, Tok};
use crate::sheet::parse_cell_ref;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Text(String),
    Bool(bool),
    ErrorLit(SpError),
    Ref {
        sheet: Option<String>,
        row: u32,
        col: u32,
    },
    Range {
        sheet: Option<String>,
        r1: u32,
        c1: u32,
        r2: u32,
        c2: u32,
    },
    Func {
        name: String,
        args: Vec<Expr>,
    },
    Unary {
        negate: bool,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Percent(Box<Expr>),
    /// A bare name that is not a cell reference (a defined name we do not
    /// resolve). Evaluation turns it into #NAME?.
    Name(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
}

impl ParseError {
    fn new(message: impl Into<String>) -> ParseError {
        ParseError {
            message: message.into(),
        }
    }
}

impl From<LexError> for ParseError {
    fn from(e: LexError) -> ParseError {
        ParseError::new(format!("{} at offset {}", e.message, e.pos))
    }
}

/// Parse a formula. A leading `=` is optional (the CLI stores the `=`, users
/// paste both spellings).
pub fn parse_formula(input: &str) -> Result<Expr, ParseError> {
    let trimmed = input.trim();
    let body = trimmed.strip_prefix('=').unwrap_or(trimmed);
    if body.trim().is_empty() {
        return Err(ParseError::new("empty formula"));
    }
    let tokens = tokenize(body)?;
    let mut p = Parser {
        toks: tokens,
        pos: 0,
    };
    let e = p.expr()?;
    if !matches!(p.peek(), Tok::Eof) {
        return Err(ParseError::new("unexpected trailing tokens"));
    }
    Ok(e)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos]
    }

    fn next(&mut self) -> Tok {
        let t = self.toks[self.pos].clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn eat_op(&mut self, op: Op) -> bool {
        if *self.peek() == Tok::Op(op) {
            self.next();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, want: Tok, what: &str) -> Result<(), ParseError> {
        if *self.peek() == want {
            self.next();
            Ok(())
        } else {
            Err(ParseError::new(format!("expected {what}")))
        }
    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        self.comparison()
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.concat()?;
        loop {
            let op = match self.peek() {
                Tok::Op(Op::Eq) => BinOp::Eq,
                Tok::Op(Op::Ne) => BinOp::Ne,
                Tok::Op(Op::Lt) => BinOp::Lt,
                Tok::Op(Op::Gt) => BinOp::Gt,
                Tok::Op(Op::Le) => BinOp::Le,
                Tok::Op(Op::Ge) => BinOp::Ge,
                _ => break,
            };
            self.next();
            let right = self.concat()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn concat(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.additive()?;
        while self.eat_op(Op::Amp) {
            let right = self.additive()?;
            left = Expr::Binary {
                op: BinOp::Concat,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn additive(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.multiplicative()?;
        loop {
            let op = if self.eat_op(Op::Plus) {
                BinOp::Add
            } else if self.eat_op(Op::Minus) {
                BinOp::Sub
            } else {
                break;
            };
            let right = self.multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn multiplicative(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.power()?;
        loop {
            let op = if self.eat_op(Op::Star) {
                BinOp::Mul
            } else if self.eat_op(Op::Slash) {
                BinOp::Div
            } else {
                break;
            };
            let right = self.power()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn power(&mut self) -> Result<Expr, ParseError> {
        let base = self.unary()?;
        if self.eat_op(Op::Caret) {
            let exp = self.power()?;
            return Ok(Expr::Binary {
                op: BinOp::Pow,
                left: Box::new(base),
                right: Box::new(exp),
            });
        }
        Ok(base)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.eat_op(Op::Minus) {
            let inner = self.unary()?;
            return Ok(Expr::Unary {
                negate: true,
                expr: Box::new(inner),
            });
        }
        if self.eat_op(Op::Plus) {
            let inner = self.unary()?;
            return Ok(Expr::Unary {
                negate: false,
                expr: Box::new(inner),
            });
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.primary()?;
        while self.eat_op(Op::Percent) {
            e = Expr::Percent(Box::new(e));
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        match self.next() {
            Tok::Number(n) => Ok(Expr::Num(n)),
            Tok::Text(s) => Ok(Expr::Text(s)),
            Tok::ErrorLit(e) => Ok(Expr::ErrorLit(e)),
            Tok::LParen => {
                let e = self.expr()?;
                self.expect(Tok::RParen, "')'")?;
                Ok(e)
            }
            Tok::Word(w) => {
                if *self.peek() == Tok::LParen {
                    self.next();
                    let args = self.call_args()?;
                    Ok(Expr::Func {
                        name: w.to_ascii_uppercase(),
                        args,
                    })
                } else if let Some(cell) = self.ref_tail(&w, None)? {
                    Ok(cell)
                } else if w.eq_ignore_ascii_case("TRUE") {
                    Ok(Expr::Bool(true))
                } else if w.eq_ignore_ascii_case("FALSE") {
                    Ok(Expr::Bool(false))
                } else {
                    Ok(Expr::Name(w))
                }
            }
            Tok::SheetPrefix(sheet) => match self.next() {
                Tok::Word(w) => match self.ref_tail(&w, Some(sheet.clone()))? {
                    Some(e) => Ok(e),
                    None => Err(ParseError::new(format!(
                        "expected a cell reference after '{sheet}!'"
                    ))),
                },
                _ => Err(ParseError::new(
                    "expected a cell reference after sheet name",
                )),
            },
            other => Err(ParseError::new(format!("unexpected token {other:?}"))),
        }
    }

    /// Finish a reference: a single cell, optionally followed by `:cell`.
    /// Returns None when `word` is not a cell address at all.
    fn ref_tail(&mut self, word: &str, sheet: Option<String>) -> Result<Option<Expr>, ParseError> {
        let (row, col) = match parse_cell_ref(word) {
            Some(rc) => rc,
            None => return Ok(None),
        };
        if *self.peek() != Tok::Colon {
            return Ok(Some(Expr::Ref { sheet, row, col }));
        }
        self.next();
        let (end_sheet, end_word) = match self.next() {
            Tok::Word(w) => (None, w),
            Tok::SheetPrefix(s) => match self.next() {
                Tok::Word(w) => (Some(s), w),
                _ => return Err(ParseError::new("expected a cell reference after ':'")),
            },
            _ => return Err(ParseError::new("expected a cell reference after ':'")),
        };
        let (r2, c2) = parse_cell_ref(&end_word)
            .ok_or_else(|| ParseError::new(format!("invalid range end '{end_word}'")))?;
        // Excel allows the sheet on either endpoint but not two different
        // sheets inside one range.
        let sheet = match (sheet, end_sheet) {
            (Some(a), Some(b)) if !a.eq_ignore_ascii_case(&b) => {
                return Err(ParseError::new("range spans two different sheets"))
            }
            (Some(a), _) => Some(a),
            (None, b) => b,
        };
        Ok(Some(Expr::Range {
            sheet,
            r1: row.min(r2),
            c1: col.min(c2),
            r2: row.max(r2),
            c2: col.max(c2),
        }))
    }

    /// Parse `expr (',' expr)* ')'`; the opening paren is already consumed.
    fn call_args(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut args = Vec::new();
        if *self.peek() == Tok::RParen {
            self.next();
            return Ok(args);
        }
        loop {
            args.push(self.expr()?);
            if *self.peek() == Tok::Comma {
                self.next();
                continue;
            }
            self.expect(Tok::RParen, "')' or ','")?;
            return Ok(args);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(n: f64) -> Box<Expr> {
        Box::new(Expr::Num(n))
    }

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        let e = parse_formula("1+2*3").unwrap();
        assert_eq!(
            e,
            Expr::Binary {
                op: BinOp::Add,
                left: num(1.0),
                right: Box::new(Expr::Binary {
                    op: BinOp::Mul,
                    left: num(2.0),
                    right: num(3.0)
                }),
            }
        );
    }

    #[test]
    fn unary_minus_binds_tighter_than_caret() {
        // -2^2 must parse as (-2)^2, which is 4 in Excel.
        let e = parse_formula("-2^2").unwrap();
        assert_eq!(
            e,
            Expr::Binary {
                op: BinOp::Pow,
                left: Box::new(Expr::Unary {
                    negate: true,
                    expr: num(2.0)
                }),
                right: num(2.0),
            }
        );
    }

    #[test]
    fn caret_is_right_associative() {
        let e = parse_formula("2^3^2").unwrap();
        assert_eq!(
            e,
            Expr::Binary {
                op: BinOp::Pow,
                left: num(2.0),
                right: Box::new(Expr::Binary {
                    op: BinOp::Pow,
                    left: num(3.0),
                    right: num(2.0)
                }),
            }
        );
    }

    #[test]
    fn concat_sits_between_arithmetic_and_comparison() {
        let e = parse_formula(r#"1&2+3"#).unwrap();
        assert_eq!(
            e,
            Expr::Binary {
                op: BinOp::Concat,
                left: num(1.0),
                right: Box::new(Expr::Binary {
                    op: BinOp::Add,
                    left: num(2.0),
                    right: num(3.0)
                }),
            }
        );
        let c = parse_formula(r#""a"="A""#).unwrap();
        assert!(matches!(c, Expr::Binary { op: BinOp::Eq, .. }));
    }

    #[test]
    fn percent_is_postfix_and_stacks() {
        assert_eq!(parse_formula("50%").unwrap(), Expr::Percent(num(50.0)));
        assert_eq!(
            parse_formula("50%%").unwrap(),
            Expr::Percent(Box::new(Expr::Percent(num(50.0))))
        );
    }

    #[test]
    fn refs_ranges_and_function_calls() {
        assert_eq!(
            parse_formula("A1").unwrap(),
            Expr::Ref {
                sheet: None,
                row: 1,
                col: 1
            }
        );
        assert_eq!(
            parse_formula("$B$2:$C$3").unwrap(),
            Expr::Range {
                sheet: None,
                r1: 2,
                c1: 2,
                r2: 3,
                c2: 3
            }
        );
        assert_eq!(
            parse_formula("'Q1 Data'!A1:B2").unwrap(),
            Expr::Range {
                sheet: Some("Q1 Data".into()),
                r1: 1,
                c1: 1,
                r2: 2,
                c2: 2
            }
        );
        let f = parse_formula("sum(A1:B2, 3)").unwrap();
        match f {
            Expr::Func { name, args } => {
                assert_eq!(name, "SUM");
                assert_eq!(args.len(), 2);
                assert!(matches!(args[0], Expr::Range { .. }));
            }
            other => panic!("expected function, got {other:?}"),
        }
        // A word that *looks* like a cell but is followed by '(' is a call.
        assert!(matches!(
            parse_formula("LOG10(100)").unwrap(),
            Expr::Func { .. }
        ));
    }

    #[test]
    fn bools_names_and_errors() {
        assert_eq!(parse_formula("TRUE").unwrap(), Expr::Bool(true));
        assert_eq!(parse_formula("false").unwrap(), Expr::Bool(false));
        assert_eq!(
            parse_formula("MyName").unwrap(),
            Expr::Name("MyName".into())
        );
        assert_eq!(
            parse_formula("#N/A").unwrap(),
            Expr::ErrorLit(SpError::na())
        );
    }

    #[test]
    fn leading_equals_is_optional() {
        assert_eq!(
            parse_formula("=1+1").unwrap(),
            parse_formula("1+1").unwrap()
        );
        assert!(parse_formula("=").is_err());
    }

    #[test]
    fn rejects_broken_syntax() {
        assert!(parse_formula("1+").is_err());
        assert!(parse_formula("(1").is_err());
        assert!(parse_formula("SUM(1,").is_err());
        assert!(parse_formula("A1:").is_err());
        assert!(parse_formula("1 2").is_err());
        assert!(parse_formula("Sheet1!").is_err());
        assert!(parse_formula("Sheet1!A1:Sheet2!B2").is_err());
    }

    #[test]
    fn range_endpoints_normalise() {
        assert_eq!(
            parse_formula("B2:A1").unwrap(),
            Expr::Range {
                sheet: None,
                r1: 1,
                c1: 1,
                r2: 2,
                c2: 2
            }
        );
    }
}

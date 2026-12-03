// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Lexer for Excel formula text. The one genuinely context-sensitive piece of
// Excel syntax — telling a function name like `LOG10(` from a cell reference
// like `LOG10` — is deliberately left to the parser: the lexer emits a single
// `Word` token and the parser picks the interpretation from the following
// token. Sheet-qualified references (`Sheet1!A1`, `'Q1 Data'!B2`) are folded
// into a `SheetPrefix` token so the parser never has to look back.

use crate::error::{ErrCode, SpError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Amp,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Number(f64),
    Text(String),
    Word(String),
    SheetPrefix(String),
    ErrorLit(SpError),
    Op(Op),
    LParen,
    RParen,
    Comma,
    Colon,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub pos: usize,
}

impl LexError {
    fn new(message: impl Into<String>, pos: usize) -> LexError {
        LexError {
            message: message.into(),
            pos,
        }
    }
}

pub fn tokenize(input: &str) -> Result<Vec<Tok>, LexError> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        match c {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b'(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            b')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            b',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            b':' => {
                out.push(Tok::Colon);
                i += 1;
            }
            b'+' => {
                out.push(Tok::Op(Op::Plus));
                i += 1;
            }
            b'-' => {
                out.push(Tok::Op(Op::Minus));
                i += 1;
            }
            b'*' => {
                out.push(Tok::Op(Op::Star));
                i += 1;
            }
            b'/' => {
                out.push(Tok::Op(Op::Slash));
                i += 1;
            }
            b'^' => {
                out.push(Tok::Op(Op::Caret));
                i += 1;
            }
            b'%' => {
                out.push(Tok::Op(Op::Percent));
                i += 1;
            }
            b'&' => {
                out.push(Tok::Op(Op::Amp));
                i += 1;
            }
            b'=' => {
                out.push(Tok::Op(Op::Eq));
                i += 1;
            }
            b'<' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    out.push(Tok::Op(Op::Le));
                    i += 2;
                } else if i + 1 < bytes.len() && bytes[i + 1] == b'>' {
                    out.push(Tok::Op(Op::Ne));
                    i += 2;
                } else {
                    out.push(Tok::Op(Op::Lt));
                    i += 1;
                }
            }
            b'>' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    out.push(Tok::Op(Op::Ge));
                    i += 2;
                } else {
                    out.push(Tok::Op(Op::Gt));
                    i += 1;
                }
            }
            b'"' => {
                let (text, next) = lex_string(input, i)?;
                out.push(Tok::Text(text));
                i = next;
            }
            b'\'' => {
                let (name, next) = lex_quoted_name(input, i)?;
                if next < bytes.len() && bytes[next] == b'!' {
                    out.push(Tok::SheetPrefix(name));
                    i = next + 1;
                } else {
                    // A quoted defined name — not a sheet, not supported as a
                    // reference here; keep it as a word so evaluation reports
                    // #NAME? rather than a misleading syntax error.
                    out.push(Tok::Word(name));
                    i = next;
                }
            }
            b'#' => {
                let (lit, next) = lex_error_literal(input, i)?;
                out.push(Tok::ErrorLit(lit));
                i = next;
            }
            b'0'..=b'9' => {
                let (n, next) = lex_number(input, i)?;
                out.push(Tok::Number(n));
                i = next;
            }
            b'.' if i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() => {
                let (n, next) = lex_number(input, i)?;
                out.push(Tok::Number(n));
                i = next;
            }
            b'$' => {
                let (name, next) = lex_word(input, i)?;
                out.push(Tok::Word(name));
                i = next;
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => {
                let (mut name, next) = lex_word(input, i)?;
                i = next;
                if i < bytes.len() && bytes[i] == b'!' {
                    out.push(Tok::SheetPrefix(std::mem::take(&mut name)));
                    i += 1;
                } else {
                    out.push(Tok::Word(name));
                }
            }
            b'!' => return Err(LexError::new("unexpected '!'", i)),
            other => {
                return Err(LexError::new(
                    format!("unexpected character '{}'", other as char),
                    i,
                ))
            }
        }
    }
    out.push(Tok::Eof);
    Ok(out)
}

fn lex_string(input: &str, start: usize) -> Result<(String, usize), LexError> {
    let bytes = input.as_bytes();
    debug_assert_eq!(bytes[start], b'"');
    let mut i = start + 1;
    let mut out = String::new();
    loop {
        if i >= bytes.len() {
            return Err(LexError::new("unterminated string literal", start));
        }
        if bytes[i] == b'"' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                out.push('"');
                i += 2;
                continue;
            }
            return Ok((out, i + 1));
        }
        // Copy one UTF-8 character (formula text may contain unicode).
        let ch = input[i..].chars().next().expect("in-bounds char");
        out.push(ch);
        i += ch.len_utf8();
    }
}

fn lex_quoted_name(input: &str, start: usize) -> Result<(String, usize), LexError> {
    let bytes = input.as_bytes();
    let mut i = start + 1;
    let mut out = String::new();
    loop {
        if i >= bytes.len() {
            return Err(LexError::new("unterminated sheet name", start));
        }
        if bytes[i] == b'\'' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                out.push('\'');
                i += 2;
                continue;
            }
            if out.is_empty() {
                return Err(LexError::new("empty sheet name", start));
            }
            return Ok((out, i + 1));
        }
        let ch = input[i..].chars().next().expect("in-bounds char");
        out.push(ch);
        i += ch.len_utf8();
    }
}

fn lex_error_literal(input: &str, start: usize) -> Result<(SpError, usize), LexError> {
    let bytes = input.as_bytes();
    let mut i = start + 1;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() || c == b'/' || c == b'!' || c == b'?' {
            i += 1;
        } else {
            break;
        }
    }
    let text = &input[start..i];
    match ErrCode::from_literal(text) {
        Some(code) => Ok((SpError::new(code), i)),
        None => Err(LexError::new(
            format!("unknown error literal '{text}'"),
            start,
        )),
    }
}

fn lex_number(input: &str, start: usize) -> Result<(f64, usize), LexError> {
    let bytes = input.as_bytes();
    let mut i = start;
    let mut saw_digit = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        saw_digit = true;
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            saw_digit = true;
            i += 1;
        }
    }
    if !saw_digit {
        return Err(LexError::new("malformed number", start));
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == exp_start {
            return Err(LexError::new("malformed exponent", i));
        }
        i = j;
    }
    let text = &input[start..i];
    let n: f64 = text
        .parse()
        .map_err(|_| LexError::new("malformed number", start))?;
    Ok((n, i))
}

/// Words may contain letters, digits, underscores and periods. A leading `$`
/// form is restricted to `$?letters$?digits` so `$A$1` is one token and a stray
/// `$` is rejected instead of silently becoming part of a name.
fn lex_word(input: &str, start: usize) -> Result<(String, usize), LexError> {
    let bytes = input.as_bytes();
    let mut i = start;
    if bytes[i] == b'$' {
        i += 1;
        let letters_start = i;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        if i == letters_start || i - letters_start > 3 {
            return Err(LexError::new("malformed reference", start));
        }
        if i < bytes.len() && bytes[i] == b'$' {
            i += 1;
        }
        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == digits_start {
            return Err(LexError::new("malformed reference", start));
        }
        return Ok((input[start..i].to_string(), i));
    }
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() || c == b'_' || c == b'.' {
            i += 1;
        } else {
            break;
        }
    }
    if i == start {
        return Err(LexError::new("unexpected character", start));
    }
    Ok((input[start..i].to_string(), i))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok> {
        tokenize(s).expect("lexed")
    }

    #[test]
    fn numbers_text_and_operators() {
        assert_eq!(
            toks("1+2.5*-3^2"),
            vec![
                Tok::Number(1.0),
                Tok::Op(Op::Plus),
                Tok::Number(2.5),
                Tok::Op(Op::Star),
                Tok::Op(Op::Minus),
                Tok::Number(3.0),
                Tok::Op(Op::Caret),
                Tok::Number(2.0),
                Tok::Eof
            ]
        );
        assert_eq!(toks(".5").remove(0), Tok::Number(0.5));
        assert_eq!(toks("1e3").remove(0), Tok::Number(1000.0));
        assert_eq!(toks("1E-3").remove(0), Tok::Number(0.001));
    }

    #[test]
    fn strings_unescape_doubled_quotes() {
        assert_eq!(toks(r#""a""b""#)[0], Tok::Text("a\"b".into()));
        assert_eq!(toks(r#""hello world""#)[0], Tok::Text("hello world".into()));
        assert_eq!(toks(r#""""#)[0], Tok::Text(String::new()));
        assert_eq!(toks("\"héllo\"")[0], Tok::Text("héllo".into()));
    }

    #[test]
    fn comparison_operators_are_two_char_aware() {
        let ops = toks("= <> < > <= >=");
        assert_eq!(
            ops,
            vec![
                Tok::Op(Op::Eq),
                Tok::Op(Op::Ne),
                Tok::Op(Op::Lt),
                Tok::Op(Op::Gt),
                Tok::Op(Op::Le),
                Tok::Op(Op::Ge),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn words_and_sheet_prefixes() {
        assert_eq!(toks("SUM")[0], Tok::Word("SUM".into()));
        assert_eq!(toks("A1")[0], Tok::Word("A1".into()));
        assert_eq!(toks("$A$1")[0], Tok::Word("$A$1".into()));
        assert_eq!(toks("LOG10")[0], Tok::Word("LOG10".into()));
        assert_eq!(toks("Sheet1!A1")[0], Tok::SheetPrefix("Sheet1".into()));
        assert_eq!(toks("Sheet1!A1")[1], Tok::Word("A1".into()));
        assert_eq!(toks("'Q1 Data'!B2")[0], Tok::SheetPrefix("Q1 Data".into()));
        assert_eq!(toks("'it''s'!A1")[0], Tok::SheetPrefix("it's".into()));
    }

    #[test]
    fn error_literals() {
        assert_eq!(toks("#N/A")[0], Tok::ErrorLit(SpError::na()));
        assert_eq!(toks("#DIV/0!")[0], Tok::ErrorLit(SpError::div0()));
        assert_eq!(toks("#VALUE!+1")[0], Tok::ErrorLit(SpError::value()));
        assert_eq!(toks("#REF!")[0], Tok::ErrorLit(SpError::reference()));
        assert!(tokenize("#WHAT?").is_err());
    }

    #[test]
    fn rejects_malformed_input() {
        assert!(tokenize("\"unterminated").is_err());
        assert!(tokenize("'unterminated").is_err());
        assert!(tokenize("1e").is_err());
        assert!(tokenize("$1").is_err());
        assert!(tokenize("!A1").is_err());
        assert!(tokenize("a ~ b").is_err());
    }
}

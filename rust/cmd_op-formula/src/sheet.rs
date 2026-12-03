// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// A1 addressing and the sheet snapshot the evaluator reads from.
//
// The evaluator never touches Open XML: the conformance harness loads the
// values the CLI produced from a workbook into a `Workbook` and the same
// formula text is then evaluated against that snapshot. Keeping the read side
// this small makes the oracle independent of the file writer it is checking.

use crate::value::Value;
use std::collections::BTreeMap;

pub const MAX_ROW: u32 = 1_048_576;
pub const MAX_COL: u32 = 16_384;

/// Parse a bare A1 address (absolute markers allowed) into 1-based (row, col).
/// Rejects addresses outside the sheet grid and anything with extra characters.
pub fn parse_cell_ref(s: &str) -> Option<(u32, u32)> {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && b[i] == b'$' {
        i += 1;
    }
    let col_start = i;
    while i < b.len() && b[i].is_ascii_alphabetic() {
        i += 1;
    }
    let letters = &s[col_start..i];
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    if i < b.len() && b[i] == b'$' {
        i += 1;
    }
    let row_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i != b.len() || row_start == i {
        return None;
    }
    let digits = &s[row_start..i];
    if digits.len() > 7 {
        return None;
    }
    let mut col: u32 = 0;
    for c in letters.bytes() {
        col = col
            .checked_mul(26)?
            .checked_add((c.to_ascii_uppercase() - b'A' + 1) as u32)?;
    }
    let row: u32 = digits.parse().ok()?;
    if row < 1 || row > MAX_ROW || col < 1 || col > MAX_COL {
        return None;
    }
    Some((row, col))
}

/// 1-based column index to letters (1 -> A, 27 -> AA, 16384 -> XFD).
pub fn column_name(mut col: u32) -> String {
    let mut out = Vec::new();
    while col > 0 {
        let rem = ((col - 1) % 26) as u8;
        out.push(b'A' + rem);
        col = (col - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).expect("ascii column letters")
}

/// Render a 1-based (row, col) as an A1 address.
pub fn cell_name(row: u32, col: u32) -> String {
    format!("{}{}", column_name(col), row)
}

/// Read-only cell source. `sheet` is `None` for the formula's own sheet.
pub trait SheetAccess {
    fn cell(&self, sheet: Option<&str>, row: u32, col: u32) -> Value;
    fn has_sheet(&self, name: &str) -> bool;
}

/// In-memory workbook snapshot keyed case-insensitively by sheet name, which
/// mirrors how Excel resolves sheet references in formulas.
#[derive(Debug, Clone, Default)]
pub struct Workbook {
    sheets: BTreeMap<String, (String, BTreeMap<(u32, u32), Value>)>,
}

impl Workbook {
    pub fn new() -> Workbook {
        Workbook::default()
    }

    pub fn add_sheet(&mut self, name: &str) {
        self.sheets
            .entry(name.to_lowercase())
            .or_insert_with(|| (name.to_string(), BTreeMap::new()));
    }

    pub fn set(&mut self, sheet: &str, row: u32, col: u32, value: Value) {
        let key = sheet.to_lowercase();
        let entry = self
            .sheets
            .entry(key)
            .or_insert_with(|| (sheet.to_string(), BTreeMap::new()));
        entry.1.insert((row, col), value);
    }

    pub fn sheet_names(&self) -> Vec<String> {
        self.sheets.values().map(|(name, _)| name.clone()).collect()
    }

    pub fn cell_count(&self) -> usize {
        self.sheets.values().map(|(_, cells)| cells.len()).sum()
    }

    /// Number of non-blank cells in a rectangular block — used by COUNTA-style
    /// diagnostics in the CLI.
    pub fn non_blank_in(&self, sheet: Option<&str>, r1: u32, c1: u32, r2: u32, c2: u32) -> usize {
        let mut n = 0;
        for r in r1..=r2 {
            for c in c1..=c2 {
                if !self.cell(sheet, r, c).is_blank() {
                    n += 1;
                }
            }
        }
        n
    }
}

impl SheetAccess for Workbook {
    fn cell(&self, sheet: Option<&str>, row: u32, col: u32) -> Value {
        let key = match sheet {
            None => return Value::Blank,
            Some(name) => name.to_lowercase(),
        };
        match self.sheets.get(&key) {
            None => Value::Error(crate::error::SpError::reference()),
            Some((_, cells)) => cells.get(&(row, col)).cloned().unwrap_or(Value::Blank),
        }
    }

    fn has_sheet(&self, name: &str) -> bool {
        self.sheets.contains_key(&name.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::SpError;

    #[test]
    fn parses_plain_and_absolute_refs() {
        assert_eq!(parse_cell_ref("A1"), Some((1, 1)));
        assert_eq!(parse_cell_ref("$B$2"), Some((2, 2)));
        assert_eq!(parse_cell_ref("AA10"), Some((10, 27)));
        assert_eq!(parse_cell_ref("$XFD$1048576"), Some((MAX_ROW, MAX_COL)));
        assert_eq!(parse_cell_ref("XFD1048576"), Some((MAX_ROW, MAX_COL)));
    }

    #[test]
    fn rejects_bad_refs() {
        assert_eq!(parse_cell_ref("A0"), None);
        assert_eq!(parse_cell_ref("A"), None);
        assert_eq!(parse_cell_ref("1"), None);
        assert_eq!(parse_cell_ref(""), None);
        assert_eq!(parse_cell_ref("XFE1"), None);
        assert_eq!(parse_cell_ref("A1048577"), None);
        assert_eq!(parse_cell_ref("A1B"), None);
        assert_eq!(parse_cell_ref("AAAA1"), None);
        assert_eq!(parse_cell_ref("A 1"), None);
        assert_eq!(parse_cell_ref("A-1"), None);
    }

    #[test]
    fn column_names_round_trip() {
        for col in [1u32, 2, 26, 27, 28, 52, 53, 702, 703, MAX_COL] {
            assert_eq!(
                parse_cell_ref(&format!("{}1", column_name(col))),
                Some((1, col))
            );
        }
        assert_eq!(column_name(1), "A");
        assert_eq!(column_name(26), "Z");
        assert_eq!(column_name(27), "AA");
        assert_eq!(column_name(702), "ZZ");
        assert_eq!(column_name(703), "AAA");
    }

    #[test]
    fn workbook_lookup_is_case_insensitive() {
        let mut wb = Workbook::new();
        wb.add_sheet("Sheet1");
        wb.set("sheet1", 1, 1, Value::Number(7.0));
        assert_eq!(wb.cell(Some("SHEET1"), 1, 1), Value::Number(7.0));
        assert_eq!(
            wb.cell(Some("Missing"), 1, 1),
            Value::Error(SpError::reference())
        );
        assert_eq!(wb.cell(None, 1, 1), Value::Blank);
        assert!(wb.has_sheet("sheet1"));
        assert_eq!(wb.sheet_names(), vec!["Sheet1".to_string()]);
    }

    #[test]
    fn non_blank_counts() {
        let mut wb = Workbook::new();
        wb.add_sheet("S");
        wb.set("S", 1, 1, Value::Number(1.0));
        wb.set("S", 2, 1, Value::text(""));
        assert_eq!(wb.non_blank_in(Some("S"), 1, 1, 3, 1), 2);
    }
}

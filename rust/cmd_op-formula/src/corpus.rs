// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// The conformance corpus and the data grid it runs against.
//
// Everything here is data, not behaviour: the same `seed_cells()` feeds the
// real CLI and the local workbook snapshot, so the two evaluators always see
// identical inputs, and `core.tsv` is the list of formulas both sides evaluate.
//
// The grid (sheet "Sheet1"):
//
//   A1:A10   1..10            C1:C5   10,20,30,40,50      E1:E5  1.5..5.5
//   A11      0                D1:D5   5,4,3,2,1  (desc)   F1:F5  10,40,20,50,30
//   A12:A16  -2,-0.5,0.5,2,3.25
//   B1:B5    apple, banana, cherry, date, elderberry
//   G1:G5    "  alpha  ", Beta, gamma ray, x, yyy

use crate::sheet::cell_name;
use crate::sheet::Workbook;
use crate::value::Value;

pub struct Case {
    pub formula: String,
    pub note: String,
    pub line: usize,
}

/// Marker for corpus lines where the local evaluator intentionally follows
/// Excel while the shipped CLI is known to disagree. Such mismatches are
/// reported separately by the harness instead of failing the release gate,
/// so a CLI regression later still shows up as an unexpected failure.
pub const KNOWN_DIVERGENCE: &str = "KNOWN-DIVERGENCE";

impl Case {
    pub fn is_known_divergence(&self) -> bool {
        self.note.contains(KNOWN_DIVERGENCE)
    }
}

/// Column where the harness writes formulas and reads results (H).
pub const FORMULA_COL: u32 = 8;

/// Parse the embedded corpus. Blank lines and `#` comments are skipped; each
/// case is `formula<TAB>note` and the note is optional.
pub fn load_core() -> Vec<Case> {
    let mut cases = Vec::new();
    for (idx, raw) in include_str!("../corpus/core.tsv").lines().enumerate() {
        let line = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (formula, note) = match trimmed.split_once('\t') {
            Some((f, n)) => (f.trim(), n.trim()),
            None => (trimmed, ""),
        };
        if formula.is_empty() {
            continue;
        }
        cases.push(Case {
            formula: formula.to_string(),
            note: note.to_string(),
            line,
        });
    }
    cases
}

pub fn cell_of(index: usize) -> String {
    cell_name(index as u32 + 1, FORMULA_COL)
}

pub fn formula_path(index: usize) -> String {
    format!("/Sheet1/{}", cell_of(index))
}

pub fn result_range(count: usize) -> String {
    format!("/Sheet1/H1:H{count}")
}

/// The fixed data grid, as (row, col, value) triples.
pub fn seed_cells() -> Vec<(u32, u32, Value)> {
    let mut cells = Vec::new();
    for i in 1..=10u32 {
        cells.push((i, 1, Value::Number(i as f64)));
    }
    cells.push((11, 1, Value::Number(0.0)));
    for (offset, n) in [-2.0, -0.5, 0.5, 2.0, 3.25].iter().enumerate() {
        cells.push((12 + offset as u32, 1, Value::Number(*n)));
    }
    for (i, text) in ["apple", "banana", "cherry", "date", "elderberry"]
        .iter()
        .enumerate()
    {
        cells.push((i as u32 + 1, 2, Value::Text((*text).to_string())));
    }
    for (i, n) in [10.0, 20.0, 30.0, 40.0, 50.0].iter().enumerate() {
        cells.push((i as u32 + 1, 3, Value::Number(*n)));
    }
    for (i, n) in [5.0, 4.0, 3.0, 2.0, 1.0].iter().enumerate() {
        cells.push((i as u32 + 1, 4, Value::Number(*n)));
    }
    for (i, n) in [1.5, 2.5, 3.5, 4.5, 5.5].iter().enumerate() {
        cells.push((i as u32 + 1, 5, Value::Number(*n)));
    }
    for (i, n) in [10.0, 40.0, 20.0, 50.0, 30.0].iter().enumerate() {
        cells.push((i as u32 + 1, 6, Value::Number(*n)));
    }
    for (i, text) in ["  alpha  ", "Beta", "gamma ray", "x", "yyy"]
        .iter()
        .enumerate()
    {
        cells.push((i as u32 + 1, 7, Value::Text((*text).to_string())));
    }
    cells
}

pub fn standard_workbook() -> Workbook {
    let mut wb = Workbook::new();
    wb.add_sheet("Sheet1");
    for (row, col, value) in seed_cells() {
        wb.set("Sheet1", row, col, value);
    }
    wb
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::SheetAccess;

    #[test]
    fn corpus_is_present_and_well_formed() {
        let cases = load_core();
        assert!(cases.len() >= 200, "corpus shrank to {} cases", cases.len());
        for c in &cases {
            assert!(
                c.formula.starts_with('='),
                "line {}: formula must start with '='",
                c.line
            );
            assert!(!c.formula.contains('\t'));
        }
    }

    #[test]
    fn grid_has_expected_anchor_values() {
        let wb = standard_workbook();
        assert_eq!(wb.cell(Some("Sheet1"), 1, 1), Value::Number(1.0));
        assert_eq!(wb.cell(Some("Sheet1"), 10, 1), Value::Number(10.0));
        assert_eq!(wb.cell(Some("Sheet1"), 16, 1), Value::Number(3.25));
        assert_eq!(wb.cell(Some("Sheet1"), 1, 2), Value::text("apple"));
        assert_eq!(wb.cell(Some("Sheet1"), 5, 4), Value::Number(1.0));
        assert_eq!(wb.cell(Some("Sheet1"), 3, 7), Value::text("gamma ray"));
        assert_eq!(wb.cell_count(), seed_cells().len());
    }

    #[test]
    fn known_divergence_marker_is_recognised() {
        let known = Case {
            formula: "=1".into(),
            note: "some; KNOWN-DIVERGENCE: CLI differs".into(),
            line: 1,
        };
        let plain = Case {
            formula: "=1".into(),
            note: "ordinary".into(),
            line: 2,
        };
        assert!(known.is_known_divergence());
        assert!(!plain.is_known_divergence());
    }

    #[test]
    fn paths_are_stable() {
        assert_eq!(cell_of(0), "H1");
        assert_eq!(formula_path(0), "/Sheet1/H1");
        assert_eq!(result_range(3), "/Sheet1/H1:H3");
    }

    #[test]
    fn every_corpus_formula_parses() {
        for c in load_core() {
            crate::parser::parse_formula(&c.formula)
                .unwrap_or_else(|e| panic!("line {}: {} ({})", c.line, c.formula, e.message));
        }
    }

    #[test]
    fn every_corpus_formula_evaluates_without_panicking() {
        let wb = standard_workbook();
        for c in load_core() {
            let _ = crate::evaluator::eval_text(&c.formula, &wb, Some("Sheet1"));
        }
    }
}

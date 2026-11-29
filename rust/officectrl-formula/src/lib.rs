// Copyright 2026 OfficeCTRL (https://github.com/karlmoriaty/OfficeCTRL)
// SPDX-License-Identifier: Apache-2.0
//
// A dependency-free Excel formula engine and conformance oracle.
//
// The engine exists to *check* OfficeCTRL, not to replace its C# evaluator:
// `officectrl-formula conformance <binary>` seeds a workbook with a fixed data
// grid through the real CLI, fills a column with corpus formulas, reads the
// values back, and re-evaluates the same formulas here against the same data.
// Any disagreement is a bug on one side and fails CI.
//
// Layering:
//
//   lexer -> parser -> evaluator -> functions
//                       |
//   sheet (A1 refs, workbook snapshot)
//   value (coercion, General formatting, matrices)
//   json  (CLI envelope parsing and batch command generation)
//   conformance (the differential harness)

pub mod conformance;
pub mod corpus;
pub mod error;
pub mod evaluator;
pub mod functions;
pub mod json;
pub mod lexer;
pub mod parser;
pub mod sheet;
pub mod value;

/// Crate version, surfaced by the CLI's `version` subcommand.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Evaluate one formula against a workbook snapshot. Convenience re-export so
/// callers do not have to know the evaluator internals.
pub fn evaluate(
    formula: &str,
    workbook: &sheet::Workbook,
    default_sheet: Option<&str>,
) -> Result<value::Value, evaluator::FormulaError> {
    evaluator::eval_text(formula, workbook, default_sheet)
}

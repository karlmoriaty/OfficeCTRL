// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Differential conformance harness.
//
// The oracle never imports the C# code: it drives the *real* CLI exactly as a
// user would — create a workbook, seed it, write corpus formulas, read the
// computed values back — and then re-evaluates the same formulas locally
// against the same seed data. Only the CLI's answer is treated as expected.
//
// This is what makes the Rust code worth trusting: it is checked against the
// shipped product on every release, on both CI platforms.

use crate::corpus;
use crate::json::{self, Json};
use crate::sheet::cell_name;
use crate::value::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Default, Clone)]
pub struct Options {
    pub filter: Option<String>,
    pub keep: bool,
    pub verbose: bool,
}

#[derive(Debug, Clone)]
pub struct Failure {
    pub formula: String,
    pub cell: String,
    pub expected: String,
    pub actual: String,
    pub note: String,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub total: usize,
    pub passed: usize,
    /// Mismatches on `KNOWN-DIVERGENCE` lines: real, but attributed to the
    /// shipped CLI, not to this evaluator.
    pub known: Vec<Failure>,
    pub failures: Vec<Failure>,
    pub temp_dir: Option<PathBuf>,
    pub elapsed_ms: u128,
}

pub fn run(binary: &Path, opts: &Options) -> Result<Report, String> {
    let started = Instant::now();
    if !binary.exists() {
        return Err(format!("binary not found: {}", binary.display()));
    }
    let workdir = make_temp_dir()?;
    let file = workdir.join("conformance.xlsx");

    let cases: Vec<corpus::Case> = corpus::load_core()
        .into_iter()
        .filter(|c| match &opts.filter {
            None => true,
            Some(f) => c.formula.contains(f.as_str()),
        })
        .collect();
    if cases.is_empty() {
        return Err("no corpus cases matched the filter".to_string());
    }

    let seed_path = workdir.join("seed.json");
    std::fs::write(&seed_path, seed_batch().stringify()).map_err(|e| format!("write seed: {e}"))?;
    let formulas_path = workdir.join("formulas.json");
    std::fs::write(&formulas_path, formula_batch(&cases).stringify())
        .map_err(|e| format!("write formulas: {e}"))?;

    let file_arg = file.to_string_lossy().to_string();
    run_cli(binary, &["create", &file_arg]).map_err(|e| format!("create failed: {e}"))?;
    run_cli(
        binary,
        &["batch", &file_arg, "--input", &seed_path.to_string_lossy()],
    )
    .map_err(|e| format!("seed batch failed: {e}"))?;
    run_cli(
        binary,
        &[
            "batch",
            &file_arg,
            "--input",
            &formulas_path.to_string_lossy(),
        ],
    )
    .map_err(|e| format!("formula batch failed: {e}"))?;
    let mut get_args = vec![
        "get".to_string(),
        file_arg.clone(),
        corpus::result_range(cases.len()),
        "--json".to_string(),
    ];
    let get_out = run_cli(
        binary,
        &get_args.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
    )
    .map_err(|e| format!("get failed: {e}"))?;
    get_args.clear();

    let cells = parse_cells(&get_out).map_err(|e| format!("parse get output: {e}"))?;

    // Local evaluation against the identical seed grid.
    let workbook = corpus::standard_workbook();
    let mut report = Report {
        total: cases.len(),
        temp_dir: Some(workdir.clone()),
        ..Report::default()
    };
    for (i, case) in cases.iter().enumerate() {
        let addr = corpus::cell_of(i);
        let note = case.note.clone();
        let cli = match cells.get(&addr) {
            Some(c) => c.clone(),
            None => {
                record_mismatch(
                    &mut report,
                    case,
                    Failure {
                        formula: case.formula.clone(),
                        cell: addr,
                        expected: "(missing)".into(),
                        actual: String::new(),
                        note,
                        reason: "CLI returned no cell".into(),
                    },
                );
                continue;
            }
        };
        let rust = crate::evaluator::eval_text(&case.formula, &workbook, Some("Sheet1"));
        match rust {
            Err(e) => record_mismatch(
                &mut report,
                case,
                Failure {
                    formula: case.formula.clone(),
                    cell: addr,
                    expected: cli.text.clone(),
                    actual: format!("<{e}>"),
                    note,
                    reason: "local evaluation error".into(),
                },
            ),
            Ok(value) => match verdict(&cli, &value) {
                Ok(()) => report.passed += 1,
                Err(reason) => record_mismatch(
                    &mut report,
                    case,
                    Failure {
                        formula: case.formula.clone(),
                        cell: addr,
                        expected: format!("{} ({})", cli.text, cli.type_name),
                        actual: describe(&value),
                        note,
                        reason,
                    },
                ),
            },
        }
    }

    // Release the resident (if any) before touching the directory.
    let _ = run_cli(binary, &["close", &file_arg]);
    if !opts.keep {
        remove_dir_with_retry(&workdir);
        report.temp_dir = None;
    }
    report.elapsed_ms = started.elapsed().as_millis();
    Ok(report)
}

fn record_mismatch(report: &mut Report, case: &corpus::Case, failure: Failure) {
    if case.is_known_divergence() {
        report.known.push(failure);
    } else {
        report.failures.push(failure);
    }
}

fn make_temp_dir() -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir =
        std::env::temp_dir().join(format!("cmd_op-formula-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("create temp dir: {e}"))?;
    Ok(dir)
}

fn remove_dir_with_retry(dir: &Path) {
    for attempt in 0..10 {
        match std::fs::remove_dir_all(dir) {
            Ok(()) => return,
            Err(_) if attempt < 9 => std::thread::sleep(std::time::Duration::from_millis(150)),
            Err(_) => return,
        }
    }
}

fn run_cli(binary: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new(binary)
        .args(args)
        .output()
        .map_err(|e| format!("spawn {}: {e}", binary.display()))?;
    if !output.status.success() {
        return Err(format!(
            "exit {:?}\nstdout: {}\nstderr: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).trim(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn seed_batch() -> Json {
    let items = corpus::seed_cells()
        .iter()
        .map(|(row, col, value)| {
            let props = match value {
                Value::Number(n) => Json::obj(&[("value", Json::Str(format!("{}", n)))]),
                Value::Text(s) => Json::obj(&[("text", Json::Str(s.clone()))]),
                other => panic!("unsupported seed value {other:?}"),
            };
            Json::obj(&[
                ("command", Json::Str("set".into())),
                (
                    "path",
                    Json::Str(format!("/Sheet1/{}", cell_name(*row, *col))),
                ),
                ("props", props),
            ])
        })
        .collect();
    Json::Arr(items)
}

fn formula_batch(cases: &[corpus::Case]) -> Json {
    let items = cases
        .iter()
        .enumerate()
        .map(|(i, case)| {
            Json::obj(&[
                ("command", Json::Str("set".into())),
                ("path", Json::Str(corpus::formula_path(i))),
                (
                    "props",
                    Json::obj(&[("formula", Json::Str(case.formula.clone()))]),
                ),
            ])
        })
        .collect();
    Json::Arr(items)
}

#[derive(Debug, Clone)]
struct CliCell {
    text: String,
    type_name: String,
    evaluated: bool,
}

/// Pull `{path,text,format:{type,evaluated}}` out of a `get --json` range
/// result. Keys are A1 addresses without the sheet prefix.
fn parse_cells(stdout: &str) -> Result<std::collections::BTreeMap<String, CliCell>, String> {
    let doc = json::parse(stdout).map_err(|e| format!("{} at {}", e.message, e.pos))?;
    if doc.get("success") != Some(&Json::Bool(true)) {
        return Err(format!("CLI reported failure: {}", stdout.trim()));
    }
    let data = doc.get("data").ok_or("missing data")?;
    let results = data
        .get("results")
        .and_then(|r| r.as_arr())
        .ok_or("missing results")?;
    let first = results.first().ok_or("empty results")?;
    let children = first
        .get("children")
        .and_then(|c| c.as_arr())
        .ok_or("missing children")?;
    let mut out = std::collections::BTreeMap::new();
    for child in children {
        let path = child.get("path").and_then(|p| p.as_str()).unwrap_or("");
        let key = path.rsplit('/').next().unwrap_or("").to_string();
        let text = child
            .get("text")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        let format = child.get("format");
        let type_name = format
            .and_then(|f| f.get("type"))
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        let evaluated = matches!(
            format.and_then(|f| f.get("evaluated")),
            Some(Json::Bool(true))
        );
        out.insert(
            key,
            CliCell {
                text,
                type_name,
                evaluated,
            },
        );
    }
    Ok(out)
}

fn describe(v: &Value) -> String {
    match v {
        Value::Number(n) => format!("{n} (Number)"),
        Value::Text(s) => format!("{s:?} (Text)"),
        Value::Bool(b) => format!("{} (Boolean)", if *b { "TRUE" } else { "FALSE" }),
        Value::Error(e) => format!("{} (Error)", e.code.literal()),
        Value::Blank => "(blank)".to_string(),
    }
}

fn numbers_close(a: f64, b: f64) -> bool {
    if a == b {
        return true;
    }
    let diff = (a - b).abs();
    let scale = a.abs().max(b.abs());
    diff <= 1e-9 * scale || diff <= 1e-13
}

fn parse_cli_number(text: &str) -> Option<f64> {
    crate::value::parse_number_text(text)
}

fn verdict(cli: &CliCell, rust: &Value) -> Result<(), String> {
    if !cli.evaluated {
        return Err("CLI did not evaluate the formula".into());
    }
    match rust {
        Value::Number(n) => {
            if cli.type_name != "Number" {
                return Err(format!("type mismatch: CLI {}", cli.type_name));
            }
            match parse_cli_number(&cli.text) {
                Some(c) if numbers_close(*n, c) => Ok(()),
                Some(c) => Err(format!("value mismatch: |{n} - {c}| exceeds 1e-9 relative")),
                None => Err(format!("CLI text {:?} is not numeric", cli.text)),
            }
        }
        Value::Text(s) => {
            if cli.type_name != "String" {
                return Err(format!("type mismatch: CLI {}", cli.type_name));
            }
            if *s == cli.text {
                Ok(())
            } else {
                Err("text mismatch".into())
            }
        }
        Value::Bool(b) => {
            let want = if *b { "TRUE" } else { "FALSE" };
            if cli.text == want {
                Ok(())
            } else {
                Err(format!("boolean mismatch: expected {want}"))
            }
        }
        Value::Error(e) => {
            if cli.type_name != "Error" {
                return Err(format!("type mismatch: CLI {}", cli.type_name));
            }
            if cli.text == e.code.literal() {
                Ok(())
            } else {
                Err("error code mismatch".into())
            }
        }
        Value::Blank => {
            if cli.text.is_empty() {
                Ok(())
            } else {
                Err("expected blank".into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "success": true,
      "data": {"matches": 1, "results": [{
        "path": "/Sheet1/H1:H2", "type": "range",
        "children": [
          {"path": "/Sheet1/H1", "type": "cell", "text": "3",
           "format": {"type": "Number", "evaluated": true}},
          {"path": "/Sheet1/H2", "type": "cell", "text": "TRUE",
           "format": {"type": "Boolean", "evaluated": true}}
        ]
      }]}
    }"#;

    #[test]
    fn parses_envelope() {
        let cells = parse_cells(SAMPLE).unwrap();
        assert_eq!(cells["H1"].text, "3");
        assert_eq!(cells["H1"].type_name, "Number");
        assert!(cells["H1"].evaluated);
        assert_eq!(cells["H2"].type_name, "Boolean");
    }

    #[test]
    fn rejects_failed_envelope() {
        assert!(parse_cells(r#"{"success":false,"error":{"code":"x"}}"#).is_err());
    }

    #[test]
    fn numeric_tolerance_is_relative() {
        assert!(numbers_close(0.1 + 0.2, 0.3));
        assert!(numbers_close(1e-12, 0.0) == false);
        assert!(numbers_close(1e12, 1e12 + 1.0));
        assert!(!numbers_close(1.0, 1.001));
    }

    #[test]
    fn verdicts_cover_each_value_kind() {
        let num = CliCell {
            text: "2.68".into(),
            type_name: "Number".into(),
            evaluated: true,
        };
        assert!(verdict(&num, &Value::Number(2.68)).is_ok());
        assert!(verdict(&num, &Value::Number(2.67)).is_err());
        let txt = CliCell {
            text: "yes".into(),
            type_name: "String".into(),
            evaluated: true,
        };
        assert!(verdict(&txt, &Value::text("yes")).is_ok());
        assert!(verdict(&txt, &Value::text("Yes")).is_err());
        let b = CliCell {
            text: "TRUE".into(),
            type_name: "Boolean".into(),
            evaluated: true,
        };
        assert!(verdict(&b, &Value::Bool(true)).is_ok());
        let err = CliCell {
            text: "#DIV/0!".into(),
            type_name: "Error".into(),
            evaluated: true,
        };
        assert!(verdict(&err, &Value::Error(crate::error::SpError::div0())).is_ok());
        let unevaluated = CliCell {
            text: "".into(),
            type_name: "String".into(),
            evaluated: false,
        };
        assert!(verdict(&unevaluated, &Value::Blank).is_err());
    }

    #[test]
    fn batch_jsons_are_arrays_of_set_commands() {
        let seed = seed_batch();
        let items = seed.as_arr().unwrap();
        assert_eq!(items.len(), corpus::seed_cells().len());
        assert_eq!(
            items[0].get("command").and_then(|c| c.as_str()),
            Some("set")
        );
        let formulas = formula_batch(&corpus::load_core());
        let items = formulas.as_arr().unwrap();
        assert!(items[0]
            .get("props")
            .and_then(|p| p.get("formula"))
            .is_some());
    }

    #[test]
    fn cell_keys_parse_from_paths() {
        assert_eq!(crate::sheet::parse_cell_ref("H12"), Some((12, 8)));
    }
}

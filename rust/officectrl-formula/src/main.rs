// Copyright 2026 OfficeCTRL (https://github.com/karlmoriaty/OfficeCTRL)
// SPDX-License-Identifier: Apache-2.0
//
// CLI for the formula oracle.
//
//   officectrl-formula eval "<formula>" [--cell A1=3]... [--text B1=hi]...
//                         [--default-sheet Sheet1] [--json]
//   officectrl-formula conformance <officectrl-binary> [--filter SUBSTR]
//                         [--verbose] [--keep]
//   officectrl-formula version

use officectrl_formula::conformance::{self, Options};
use officectrl_formula::json::Json;
use officectrl_formula::sheet::{parse_cell_ref, Workbook};
use officectrl_formula::value::Value;
use officectrl_formula::{evaluate, VERSION};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("version") | Some("--version") | Some("-V") => {
            println!("officectrl-formula {VERSION}");
            ExitCode::SUCCESS
        }
        Some("eval") => match eval_command(&args[1..]) {
            Ok(code) => code,
            Err(msg) => {
                eprintln!("error: {msg}");
                ExitCode::from(2)
            }
        },
        Some("conformance") => match conformance_command(&args[1..]) {
            Ok(code) => code,
            Err(msg) => {
                eprintln!("error: {msg}");
                ExitCode::from(2)
            }
        },
        _ => {
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!(
        "officectrl-formula {VERSION}\n\
         \n\
         Usage:\n\
         \x20 officectrl-formula eval <formula> [--cell A1=3]... [--text B1=hi]... [--default-sheet NAME] [--json]\n\
         \x20 officectrl-formula conformance <officectrl-binary> [--filter SUBSTR] [--verbose] [--keep]\n\
         \x20 officectrl-formula version\n"
    );
}

fn eval_command(args: &[String]) -> Result<ExitCode, String> {
    let mut formula: Option<String> = None;
    let mut sheet_name = "Sheet1".to_string();
    let mut numeric_cells: Vec<(String, f64)> = Vec::new();
    let mut text_cells: Vec<(String, String)> = Vec::new();
    let mut json_out = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cell" => {
                let spec = args.get(i + 1).ok_or("--cell needs ADDR=VALUE")?;
                let (addr, value) = spec.split_once('=').ok_or("--cell needs ADDR=VALUE")?;
                let n: f64 = value
                    .trim()
                    .parse()
                    .map_err(|_| format!("--cell {spec}: value is not a number"))?;
                numeric_cells.push((addr.trim().to_string(), n));
                i += 2;
            }
            "--text" => {
                let spec = args.get(i + 1).ok_or("--text needs ADDR=TEXT")?;
                let (addr, value) = spec.split_once('=').ok_or("--text needs ADDR=TEXT")?;
                text_cells.push((addr.trim().to_string(), value.to_string()));
                i += 2;
            }
            "--default-sheet" => {
                sheet_name = args
                    .get(i + 1)
                    .ok_or("--default-sheet needs a name")?
                    .clone();
                i += 2;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => {
                if formula.is_some() {
                    return Err("only one formula may be evaluated at a time".into());
                }
                formula = Some(other.to_string());
                i += 1;
            }
        }
    }

    let formula = formula.ok_or("missing formula")?;
    let mut wb = Workbook::new();
    wb.add_sheet(&sheet_name);
    for (addr, n) in &numeric_cells {
        let (row, col) = parse_cell_ref(addr).ok_or_else(|| format!("bad cell address {addr}"))?;
        wb.set(&sheet_name, row, col, Value::number(*n));
    }
    for (addr, text) in &text_cells {
        let (row, col) = parse_cell_ref(addr).ok_or_else(|| format!("bad cell address {addr}"))?;
        wb.set(&sheet_name, row, col, Value::text(text.clone()));
    }

    match evaluate(&formula, &wb, Some(&sheet_name)) {
        Err(e) => {
            eprintln!("error: {e}");
            Ok(ExitCode::from(1))
        }
        Ok(value) => {
            if json_out {
                let doc = Json::obj(&[
                    ("value", json_value(&value)),
                    ("display", Json::Str(value.display())),
                    ("type", Json::Str(type_name(&value).to_string())),
                ]);
                println!("{}", doc.stringify());
            } else {
                println!("{}", value.display());
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn json_value(v: &Value) -> Json {
    match v {
        Value::Number(n) => Json::Num(*n),
        Value::Text(s) => Json::Str(s.clone()),
        Value::Bool(b) => Json::Bool(*b),
        Value::Error(e) => Json::Str(e.code.literal().to_string()),
        Value::Blank => Json::Null,
    }
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Number(_) => "number",
        Value::Text(_) => "text",
        Value::Bool(_) => "boolean",
        Value::Error(_) => "error",
        Value::Blank => "blank",
    }
}

fn conformance_command(args: &[String]) -> Result<ExitCode, String> {
    let mut binary: Option<PathBuf> = None;
    let mut opts = Options::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--filter" => {
                opts.filter = Some(args.get(i + 1).ok_or("--filter needs a substring")?.clone());
                i += 2;
            }
            "--keep" => {
                opts.keep = true;
                i += 1;
            }
            "--verbose" | "-v" => {
                opts.verbose = true;
                i += 1;
            }
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => {
                binary = Some(PathBuf::from(other));
                i += 1;
            }
        }
    }
    let binary = binary.ok_or("missing path to the officectrl binary")?;
    let report = conformance::run(&binary, &opts)?;

    println!(
        "conformance: {}/{} passed in {} ms ({} failures, {} known CLI divergences)",
        report.passed,
        report.total,
        report.elapsed_ms,
        report.failures.len(),
        report.known.len()
    );
    let shown = if opts.verbose {
        report.failures.len()
    } else {
        report.failures.len().min(20)
    };
    for f in report.failures.iter().take(shown) {
        println!("FAIL [{}] {}", f.cell, f.formula);
        if !f.note.is_empty() {
            println!("      note:     {}", f.note);
        }
        println!("      CLI:      {}", f.expected);
        println!("      rust:     {}", f.actual);
        println!("      reason:   {}", f.reason);
    }
    if report.failures.len() > shown {
        println!(
            "... {} more failures (use --verbose)",
            report.failures.len() - shown
        );
    }
    if opts.verbose {
        for f in &report.known {
            println!("KNOWN [{}] {}", f.cell, f.formula);
            println!("      note:     {}", f.note);
            println!("      CLI:      {}", f.expected);
            println!("      rust:     {}", f.actual);
        }
    }
    if let Some(dir) = &report.temp_dir {
        println!("workdir kept at {}", dir.display());
    }
    if report.failures.is_empty() {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

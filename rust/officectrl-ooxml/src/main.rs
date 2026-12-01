// Copyright 2026 OfficeCTRL (https://github.com/karlmoriaty/OfficeCTRL)
// SPDX-License-Identifier: Apache-2.0
//
// officectrl-ooxml — offline inspection of Office Open XML packages.
//
// usage:
//   officectrl-ooxml inspect <file> [--json]
//   officectrl-ooxml text    <file> [--json]
//   officectrl-ooxml diff    <old> <new> [--json]
//   officectrl-ooxml verify  <file> [--json]
//   officectrl-ooxml version
//
// exit codes: 0 ok (diff: identical), 1 verification problems (diff: changes),
// 2 usage or I/O error.

use officectrl_ooxml::diff::{self, Change};
use officectrl_ooxml::office::{self, Format};
use officectrl_ooxml::report::{self, format_bytes, ratio_percent};
use officectrl_ooxml::text::{self, Extraction};
use officectrl_ooxml::zip::Archive;
use std::path::Path;
use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!("usage:");
    eprintln!("  officectrl-ooxml inspect <file> [--json]");
    eprintln!("  officectrl-ooxml text    <file> [--json]");
    eprintln!("  officectrl-ooxml diff    <old> <new> [--json]");
    eprintln!("  officectrl-ooxml verify  <file> [--json]");
    eprintln!("  officectrl-ooxml version");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        return usage();
    };
    let rest = &args[1..];
    let json = rest.iter().any(|a| a == "--json");
    let file = rest
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str);

    match command {
        "inspect" | "text" | "verify" => {
            let Some(file) = file else {
                return usage();
            };
            let bytes = match read_package(file) {
                Ok(b) => b,
                Err(message) => {
                    eprintln!("error: {file}: {message}");
                    return ExitCode::from(2);
                }
            };
            let archive = match Archive::open(&bytes) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("error: {file}: {}", e.message);
                    return ExitCode::from(2);
                }
            };
            match command {
                "inspect" => run_inspect(&archive, file, json),
                "text" => run_text(&archive, file, json),
                _ => run_verify(&archive, file, json),
            }
        }
        "diff" => {
            let files: Vec<&str> = rest
                .iter()
                .filter(|a| !a.starts_with("--"))
                .map(String::as_str)
                .collect();
            if files.len() != 2 {
                return usage();
            }
            let (old_file, new_file) = (files[0], files[1]);
            let old = match load_extraction(old_file) {
                Ok(e) => e,
                Err(message) => {
                    eprintln!("error: {old_file}: {message}");
                    return ExitCode::from(2);
                }
            };
            let new = match load_extraction(new_file) {
                Ok(e) => e,
                Err(message) => {
                    eprintln!("error: {new_file}: {message}");
                    return ExitCode::from(2);
                }
            };
            match diff::between(&old, &new) {
                Ok(diff) => run_diff(&diff, old_file, new_file, json),
                Err(e) => {
                    eprintln!("error: {}", e.message);
                    ExitCode::from(2)
                }
            }
        }
        "version" | "--version" | "-V" => {
            println!("officectrl-ooxml {}", officectrl_ooxml::VERSION);
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}

fn read_package(file: &str) -> Result<Vec<u8>, String> {
    let path = Path::new(file);
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return Err(
            "compound-file container (legacy .doc/.xls/.ppt or encrypted OOXML); \
             decrypt or convert before inspecting"
                .to_string(),
        );
    }
    Ok(bytes)
}

fn load_extraction(file: &str) -> Result<Extraction, String> {
    let bytes = read_package(file)?;
    let archive = Archive::open(&bytes).map_err(|e| e.message)?;
    text::extract(&archive).map_err(|e| e.message)
}

fn run_diff(diff: &diff::Diff, old_file: &str, new_file: &str, json: bool) -> ExitCode {
    if json {
        println!("{}", report::diff_json(diff, old_file, new_file).stringify());
    } else if diff.identical() {
        println!("ok    {old_file} and {new_file} are identical");
    } else {
        println!("format   {}", diff.format.name());
        for section in &diff.sections {
            if section.identical() {
                continue;
            }
            let note = match section.kind {
                diff::SectionKind::Matched => "",
                diff::SectionKind::OnlyOld => " (removed)",
                diff::SectionKind::OnlyNew => " (added)",
            };
            println!("== {} =={note}", section.name);
            for change in &section.changes {
                match change {
                    Change::Removed(line) => println!("- {line}"),
                    Change::Added(line) => println!("+ {line}"),
                }
            }
        }
        println!(
            "\n{} section(s): {} changed; {} line(s) added, {} removed",
            diff.sections.len(),
            diff.changed_sections(),
            diff.added(),
            diff.removed()
        );
    }
    if diff.identical() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_inspect(archive: &Archive, file: &str, json: bool) -> ExitCode {
    let inspection = match office::inspect(archive) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: {file}: {}", e.message);
            return ExitCode::from(2);
        }
    };
    if json {
        println!("{}", report::inspection_json(&inspection, file).stringify());
        return ExitCode::SUCCESS;
    }
    println!("file        {file}");
    println!("format      {}", inspection.format.name());
    if let Some(kind) = &inspection.content_type {
        println!("content     {kind}");
    }
    if let Some(main) = &inspection.main_part {
        println!("main part   {main}");
        println!(
            "main exists {}",
            if archive.find(main).is_some() {
                "yes"
            } else {
                "no"
            }
        );
    }
    println!(
        "entries     {} ({}, {:.1}% of expanded)",
        inspection.parts.len(),
        format_bytes(inspection.total_compressed),
        ratio_percent(inspection.total_compressed, inspection.total_size)
    );
    println!("expanded    {}", format_bytes(inspection.total_size));
    println!(
        "macros      {}",
        if inspection.macro_enabled {
            "yes"
        } else {
            "no"
        }
    );
    println!(
        "signed      {}",
        if inspection.signature { "yes" } else { "no" }
    );
    println!(
        "media       {} part(s), {}",
        inspection.media_entries,
        format_bytes(inspection.media_bytes)
    );
    println!("charts      {}", inspection.chart_parts);
    for target in &inspection.external_targets {
        println!("external    {target}");
    }
    let mut largest: Vec<_> = inspection.parts.iter().collect();
    largest.sort_by(|a, b| b.size.cmp(&a.size));
    println!("largest parts");
    for part in largest.iter().take(8) {
        println!(
            "  {:>10}  {:>10}  {:5.1}%  {}",
            format_bytes(part.size),
            format_bytes(part.compressed),
            ratio_percent(part.compressed, part.size),
            part.name
        );
    }
    ExitCode::SUCCESS
}

fn run_text(archive: &Archive, file: &str, json: bool) -> ExitCode {
    let extraction = match text::extract(archive) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error: {file}: {}", e.message);
            if e.message.contains("unsupported") {
                let hint = office::format_info(archive)
                    .map(|info| info.format)
                    .unwrap_or(Format::Unknown);
                eprintln!("hint: detected format is {}", hint.name());
            }
            return ExitCode::from(2);
        }
    };
    if json {
        println!("{}", report::extraction_json(&extraction, file).stringify());
        return ExitCode::SUCCESS;
    }
    for section in &extraction.sections {
        println!("== {} ==", section.name);
        for line in &section.lines {
            println!("{line}");
        }
    }
    ExitCode::SUCCESS
}

fn run_verify(archive: &Archive, file: &str, json: bool) -> ExitCode {
    let problems = match office::verify(archive) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {file}: {}", e.message);
            return ExitCode::from(2);
        }
    };
    if json {
        println!("{}", report::problems_json(&problems, file).stringify());
    } else if problems.is_empty() {
        println!("ok    {file}: package is structurally sound");
    } else {
        for problem in &problems {
            println!(
                "fail  {} [{}] {}",
                problem.part, problem.check, problem.detail
            );
        }
        println!("\n{} problem(s) in {file}", problems.len());
    }
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

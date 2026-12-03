// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// JSON output. The CLI emits one envelope-shaped object per command so the
// same bytes can be piped into jq or consumed by an agent; this module owns
// the small writer and the conversions from inspection/extraction structs.

use crate::diff::{Change, Diff, SectionKind};
use crate::office::{Inspection, Problem};
use crate::text::Extraction;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    UInt(u64),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn str(value: impl Into<String>) -> Json {
        Json::Str(value.into())
    }

    pub fn obj(entries: Vec<(&str, Json)>) -> Json {
        Json::Obj(
            entries
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    pub fn stringify(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(true) => out.push_str("true"),
            Json::Bool(false) => out.push_str("false"),
            Json::UInt(value) => out.push_str(&value.to_string()),
            Json::Num(value) => {
                if value.is_finite() {
                    out.push_str(&format_number(*value));
                } else {
                    out.push_str("null");
                }
            }
            Json::Str(value) => write_string(value, out),
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Obj(entries) => {
                out.push('{');
                for (i, (key, value)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(key, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn format_number(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        let mut text = format!("{value:.6}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text
    }
}

fn write_string(value: &str, out: &mut String) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn ratio_percent(compressed: u64, size: u64) -> f64 {
    if size == 0 {
        0.0
    } else {
        (compressed as f64 / size as f64) * 100.0
    }
}

pub fn inspection_json(inspection: &Inspection, file: &str) -> Json {
    Json::obj(vec![
        ("file", Json::str(file)),
        ("format", Json::str(inspection.format.name())),
        (
            "contentType",
            inspection
                .content_type
                .clone()
                .map(Json::Str)
                .unwrap_or(Json::Null),
        ),
        (
            "mainPart",
            inspection
                .main_part
                .clone()
                .map(Json::Str)
                .unwrap_or(Json::Null),
        ),
        ("macroEnabled", Json::Bool(inspection.macro_enabled)),
        ("signed", Json::Bool(inspection.signature)),
        ("entryCount", Json::UInt(inspection.parts.len() as u64)),
        ("uncompressedBytes", Json::UInt(inspection.total_size)),
        ("compressedBytes", Json::UInt(inspection.total_compressed)),
        (
            "ratioPercent",
            Json::Num(ratio_percent(
                inspection.total_compressed,
                inspection.total_size,
            )),
        ),
        ("mediaParts", Json::UInt(inspection.media_entries as u64)),
        ("mediaBytes", Json::UInt(inspection.media_bytes)),
        ("chartParts", Json::UInt(inspection.chart_parts as u64)),
        (
            "externalTargets",
            Json::Arr(
                inspection
                    .external_targets
                    .iter()
                    .cloned()
                    .map(Json::Str)
                    .collect(),
            ),
        ),
        (
            "parts",
            Json::Arr(
                inspection
                    .parts
                    .iter()
                    .map(|part| {
                        Json::obj(vec![
                            ("name", Json::str(&part.name)),
                            ("size", Json::UInt(part.size)),
                            ("compressed", Json::UInt(part.compressed)),
                            ("method", Json::UInt(part.method as u64)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub fn extraction_json(extraction: &Extraction, file: &str) -> Json {
    Json::obj(vec![
        ("file", Json::str(file)),
        ("format", Json::str(extraction.format.name())),
        ("lineCount", Json::UInt(extraction.line_count() as u64)),
        (
            "sections",
            Json::Arr(
                extraction
                    .sections
                    .iter()
                    .map(|section| {
                        Json::obj(vec![
                            ("name", Json::str(&section.name)),
                            (
                                "lines",
                                Json::Arr(section.lines.iter().cloned().map(Json::Str).collect()),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub fn problems_json(problems: &[Problem], file: &str) -> Json {
    Json::obj(vec![
        ("file", Json::str(file)),
        ("ok", Json::Bool(problems.is_empty())),
        (
            "problems",
            Json::Arr(
                problems
                    .iter()
                    .map(|p| {
                        Json::obj(vec![
                            ("part", Json::str(&p.part)),
                            ("check", Json::str(p.check)),
                            ("detail", Json::str(&p.detail)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub fn diff_json(diff: &Diff, old_file: &str, new_file: &str) -> Json {
    Json::obj(vec![
        ("old", Json::str(old_file)),
        ("new", Json::str(new_file)),
        ("format", Json::str(diff.format.name())),
        ("identical", Json::Bool(diff.identical())),
        ("added", Json::UInt(diff.added() as u64)),
        ("removed", Json::UInt(diff.removed() as u64)),
        ("changedSections", Json::UInt(diff.changed_sections() as u64)),
        (
            "sections",
            Json::Arr(
                diff.sections
                    .iter()
                    .map(|section| {
                        let kind = match section.kind {
                            SectionKind::Matched => "matched",
                            SectionKind::OnlyOld => "removed",
                            SectionKind::OnlyNew => "added",
                        };
                        Json::obj(vec![
                            ("name", Json::str(&section.name)),
                            ("kind", Json::str(kind)),
                            ("identical", Json::Bool(section.identical())),
                            ("added", Json::UInt(section.added as u64)),
                            ("removed", Json::UInt(section.removed as u64)),
                            (
                                "changes",
                                Json::Arr(
                                    section
                                        .changes
                                        .iter()
                                        .map(|change| {
                                            let (op, line) = match change {
                                                Change::Removed(line) => ('-', line),
                                                Change::Added(line) => ('+', line),
                                            };
                                            Json::obj(vec![
                                                ("op", Json::str(op.to_string())),
                                                ("line", Json::str(line)),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    let value = bytes as f64;
    if value < KIB {
        format!("{bytes} B")
    } else if value < KIB * KIB {
        format!("{:.1} KiB", value / KIB)
    } else if value < KIB * KIB * KIB {
        format!("{:.1} MiB", value / (KIB * KIB))
    } else {
        format!("{:.2} GiB", value / (KIB * KIB * KIB))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stringifies_objects_and_escapes() {
        let value = Json::obj(vec![
            ("name", Json::str("a\"b\\c\nd")),
            ("count", Json::UInt(3)),
            ("ratio", Json::Num(0.5)),
            ("flag", Json::Bool(true)),
            ("none", Json::Null),
            ("list", Json::Arr(vec![Json::UInt(1), Json::str("x")])),
        ]);
        assert_eq!(
            value.stringify(),
            r#"{"name":"a\"b\\c\nd","count":3,"ratio":0.5,"flag":true,"none":null,"list":[1,"x"]}"#
        );
    }

    #[test]
    fn diff_json_reports_sections_and_changes() {
        use crate::diff;
        use crate::office::Format;
        use crate::text::Section;
        let old = Extraction {
            format: Format::Docx,
            sections: vec![Section {
                name: "document".into(),
                lines: vec!["a".into(), "b".into()],
            }],
        };
        let new = Extraction {
            format: Format::Docx,
            sections: vec![Section {
                name: "document".into(),
                lines: vec!["a".into(), "c".into()],
            }],
        };
        let diff = diff::between(&old, &new).expect("diff");
        let json = diff_json(&diff, "old.docx", "new.docx").stringify();
        assert!(json.contains(r#""identical":false"#));
        assert!(json.contains(r#""op":"-","line":"b""#));
        assert!(json.contains(r#""op":"+","line":"c""#));
    }

    #[test]
    fn formats_sizes_and_ratios() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KiB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.0 MiB");
        assert_eq!(ratio_percent(1, 4), 25.0);
        assert_eq!(ratio_percent(1, 0), 0.0);
    }

    #[test]
    fn numbers_stay_compact() {
        assert_eq!(Json::Num(42.0).stringify(), "42");
        assert_eq!(Json::Num(1.25).stringify(), "1.25");
        assert_eq!(Json::Num(f64::INFINITY).stringify(), "null");
    }
}

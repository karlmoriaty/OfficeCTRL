// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Package-level understanding of an OOXML container: which Office format it
// is, which part holds the main document, whether it carries macros or
// signatures, and a structural verification pass that decompresses every
// entry (CRC checked), confirms required parts, and resolves relationship
// targets so a truncated or hand-edited file is caught without Office.

use crate::xml::{local_name, scan, Event};
use crate::zip::{Archive, Entry};
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Docx,
    Xlsx,
    Pptx,
    Unknown,
}

impl Format {
    pub fn name(self) -> &'static str {
        match self {
            Format::Docx => "docx",
            Format::Xlsx => "xlsx",
            Format::Pptx => "pptx",
            Format::Unknown => "unknown",
        }
    }

    pub fn main_part(self) -> &'static str {
        match self {
            Format::Docx => "word/document.xml",
            Format::Xlsx => "xl/workbook.xml",
            Format::Pptx => "ppt/presentation.xml",
            Format::Unknown => "",
        }
    }

    pub fn required_parts(self) -> &'static [&'static str] {
        match self {
            Format::Docx => &["[Content_Types].xml", "_rels/.rels", "word/document.xml"],
            Format::Xlsx => &["[Content_Types].xml", "_rels/.rels", "xl/workbook.xml"],
            Format::Pptx => &["[Content_Types].xml", "_rels/.rels", "ppt/presentation.xml"],
            Format::Unknown => &["[Content_Types].xml"],
        }
    }
}

#[derive(Debug, Clone)]
pub struct FormatInfo {
    pub format: Format,
    pub content_type: Option<String>,
    pub macro_enabled: bool,
}

pub fn format_info(archive: &Archive<'_>) -> Result<FormatInfo> {
    let mut content_type = None;
    let mut macro_enabled = false;
    if let Some(entry) = archive.find("[Content_Types].xml") {
        let text = archive.read_text(entry)?;
        for event in scan(&text) {
            if let Event::Start { name, attrs, .. } = &event {
                if local_name(name) != "Override" {
                    continue;
                }
                let part = attrs
                    .iter()
                    .find(|(n, _)| local_name(n) == "PartName")
                    .map(|(_, v)| v.clone());
                let kind = attrs
                    .iter()
                    .find(|(n, _)| local_name(n) == "ContentType")
                    .map(|(_, v)| v.clone());
                if kind.as_deref().map(is_macro_type).unwrap_or(false) {
                    macro_enabled = true;
                }
                if part.as_deref() == Some("/word/document.xml") {
                    content_type = kind;
                } else if part.as_deref() == Some("/xl/workbook.xml") && content_type.is_none() {
                    content_type = kind;
                } else if part.as_deref() == Some("/ppt/presentation.xml") && content_type.is_none()
                {
                    content_type = kind;
                }
            }
        }
    }

    let format = match content_type.as_deref() {
        Some(ct) if ct.contains("wordprocessingml") => Format::Docx,
        Some(ct) if ct.contains("spreadsheetml") => Format::Xlsx,
        Some(ct) if ct.contains("presentationml") => Format::Pptx,
        _ if archive.find("word/document.xml").is_some() => Format::Docx,
        _ if archive.find("xl/workbook.xml").is_some() => Format::Xlsx,
        _ if archive.find("ppt/presentation.xml").is_some() => Format::Pptx,
        _ => Format::Unknown,
    };
    if archive.find("word/vbaProject.bin").is_some()
        || archive.find("xl/vbaProject.bin").is_some()
        || archive.find("ppt/vbaProject.bin").is_some()
    {
        macro_enabled = true;
    }
    Ok(FormatInfo {
        format,
        content_type,
        macro_enabled,
    })
}

fn is_macro_type(content_type: &str) -> bool {
    content_type.contains("macroEnabled") || content_type.contains("ms-word.document.macro")
}

#[derive(Debug, Clone)]
pub struct PartInfo {
    pub name: String,
    pub size: u64,
    pub compressed: u64,
    pub method: u16,
}

#[derive(Debug, Clone)]
pub struct Inspection {
    pub format: Format,
    pub content_type: Option<String>,
    pub macro_enabled: bool,
    pub signature: bool,
    pub main_part: Option<String>,
    pub parts: Vec<PartInfo>,
    pub total_size: u64,
    pub total_compressed: u64,
    pub media_entries: usize,
    pub media_bytes: u64,
    pub external_targets: Vec<String>,
    pub chart_parts: usize,
    pub comment: Option<String>,
}

pub fn inspect(archive: &Archive<'_>) -> Result<Inspection> {
    let info = format_info(archive)?;
    let mut parts = Vec::with_capacity(archive.entries().len());
    let mut total_size = 0u64;
    let mut total_compressed = 0u64;
    let mut media_entries = 0usize;
    let mut media_bytes = 0u64;
    let mut chart_parts = 0usize;
    let mut signature = false;
    let mut comment = None;

    for entry in archive.entries() {
        parts.push(PartInfo {
            name: entry.name.clone(),
            size: entry.uncompressed_size,
            compressed: entry.compressed_size,
            method: entry.method,
        });
        if entry.is_dir() {
            continue;
        }
        total_size += entry.uncompressed_size;
        total_compressed += entry.compressed_size;
        let lower = entry.name.to_ascii_lowercase();
        if lower.contains("media/") {
            media_entries += 1;
            media_bytes += entry.uncompressed_size;
        }
        if lower.starts_with("xl/charts/") || lower.contains("/charts/chart") {
            chart_parts += 1;
        }
        if lower.contains("_xmlsignatures/") {
            signature = true;
        }
        if lower.ends_with("comments.xml") && comment.is_none() && entry.uncompressed_size > 0 {
            comment = Some(entry.name.clone());
        }
    }

    let mut external_targets = Vec::new();
    for entry in archive.entries() {
        if !entry.name.ends_with(".rels") {
            continue;
        }
        let text = match archive.read_text(entry) {
            Ok(text) => text,
            Err(_) => continue,
        };
        for event in scan(&text) {
            if let Event::Start { name, attrs, .. } = &event {
                if local_name(name) != "Relationship" {
                    continue;
                }
                let external = attrs.iter().any(|(n, v)| {
                    local_name(n) == "TargetMode" && v.eq_ignore_ascii_case("External")
                });
                if !external {
                    continue;
                }
                if let Some((_, target)) = attrs.iter().find(|(n, _)| local_name(n) == "Target") {
                    external_targets.push((*target).clone());
                }
            }
        }
    }

    Ok(Inspection {
        format: info.format,
        content_type: info.content_type,
        macro_enabled: info.macro_enabled,
        signature,
        main_part: archive
            .find(info.format.main_part())
            .map(|e| e.name.clone()),
        parts,
        total_size,
        total_compressed,
        media_entries,
        media_bytes,
        external_targets,
        chart_parts,
        comment,
    })
}

#[derive(Debug, Clone)]
pub struct Problem {
    pub part: String,
    pub check: &'static str,
    pub detail: String,
}

impl Problem {
    fn new(part: impl Into<String>, check: &'static str, detail: impl Into<String>) -> Problem {
        Problem {
            part: part.into(),
            check,
            detail: detail.into(),
        }
    }
}

/// Structural verification; an empty vector means the package is healthy.
pub fn verify(archive: &Archive<'_>) -> Result<Vec<Problem>> {
    let mut problems = Vec::new();
    let info = format_info(archive)?;

    for required in info.format.required_parts() {
        if archive.find(required).is_none() {
            problems.push(Problem::new(*required, "required-part", "missing"));
        }
    }
    if info.format == Format::Unknown {
        problems.push(Problem::new(
            "[Content_Types].xml",
            "format",
            "could not identify a Word, Excel or PowerPoint document",
        ));
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut total_size = 0u64;
    for entry in archive.entries() {
        if !entry.is_dir() && !seen.insert(entry.name.clone()) {
            problems.push(Problem::new(
                entry.name.clone(),
                "duplicate-entry",
                "name appears twice",
            ));
        }
        if entry.is_dir() {
            continue;
        }
        total_size += entry.uncompressed_size;
        if entry.method != 0 && entry.method != 8 {
            problems.push(Problem::new(
                entry.name.clone(),
                "compression",
                format!("unsupported method {}", entry.method),
            ));
            continue;
        }
        if let Err(err) = archive.read(entry) {
            problems.push(Problem::new(entry.name.clone(), "entry", err.message));
        }
    }

    if archive.entries().len() > 4 && total_size > 64 * 1024 * 1024 {
        problems.push(Problem::new(
            "(archive)",
            "expansion",
            format!("expands to {total_size} bytes; treat this file with care"),
        ));
    }

    for entry in archive.entries() {
        if !entry.name.ends_with(".rels") || entry.is_dir() {
            continue;
        }
        let base = match rels_base(&entry.name) {
            Some(base) => base,
            None => continue,
        };
        let text = match archive.read_text(entry) {
            Ok(text) => text,
            Err(_) => continue,
        };
        for event in scan(&text) {
            if let Event::Start { name, attrs, .. } = &event {
                if local_name(name) != "Relationship" {
                    continue;
                }
                let external = attrs.iter().any(|(n, v)| {
                    local_name(n) == "TargetMode" && v.eq_ignore_ascii_case("External")
                });
                if external {
                    continue;
                }
                let target = match attrs.iter().find(|(n, _)| local_name(n) == "Target") {
                    Some((_, target)) => target,
                    None => continue,
                };
                let resolved = resolve_target(&base, target);
                if resolved.is_empty() {
                    continue;
                }
                if archive.find(&resolved).is_none() {
                    problems.push(Problem::new(
                        entry.name.clone(),
                        "relationship",
                        format!("target '{resolved}' does not exist"),
                    ));
                }
            }
        }
    }
    Ok(problems)
}

/// Directory that a `.rels` part resolves targets against.
fn rels_base(rels_path: &str) -> Option<String> {
    if rels_path.starts_with("_rels/") {
        return Some(String::new());
    }
    let marker = "/_rels/";
    let idx = rels_path.rfind(marker)?;
    Some(rels_path[..idx].to_string())
}

pub fn resolve_target(base: &str, target: &str) -> String {
    if target.is_empty() || target.starts_with("http://") || target.starts_with("https://") {
        return String::new();
    }
    let raw = if let Some(stripped) = target.strip_prefix('/') {
        format!("/{stripped}")
    } else if base.is_empty() {
        target.to_string()
    } else {
        format!("{base}/{target}")
    };
    let mut stack: Vec<&str> = Vec::new();
    for segment in raw.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }
    stack.join("/")
}

pub fn read_part(archive: &Archive<'_>, name: &str) -> Result<String> {
    let entry = archive
        .find(name)
        .ok_or_else(|| Error::new(format!("package is missing part '{name}'")))?;
    archive.read_text(entry)
}

/// Entries sorted by the number in their file name, used for slide order.
pub fn sorted_by_number<'a>(entries: impl Iterator<Item = &'a Entry>) -> Vec<&'a Entry> {
    let mut list: Vec<&Entry> = entries.collect();
    list.sort_by_key(|entry| {
        let stem = entry.name.rsplit('/').next().unwrap_or("");
        let digits: String = stem.chars().filter(|c| c.is_ascii_digit()).collect();
        digits.parse::<u64>().unwrap_or(0)
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relationship_targets() {
        assert_eq!(
            resolve_target("word", "media/image1.png"),
            "word/media/image1.png"
        );
        assert_eq!(
            resolve_target("word", "../docProps/core.xml"),
            "docProps/core.xml"
        );
        assert_eq!(resolve_target("xl", "/xl/styles.xml"), "xl/styles.xml");
        assert_eq!(resolve_target("", "officeDocument"), "officeDocument");
        assert_eq!(
            resolve_target("ppt/slides", "slide1.xml"),
            "ppt/slides/slide1.xml"
        );
    }

    #[test]
    fn rels_base_names_the_owner_directory() {
        assert_eq!(
            rels_base("word/_rels/document.xml.rels").as_deref(),
            Some("word")
        );
        assert_eq!(rels_base("_rels/.rels").as_deref(), Some(""));
        assert_eq!(
            rels_base("xl/worksheets/_rels/sheet1.xml.rels").as_deref(),
            Some("xl/worksheets")
        );
        assert_eq!(rels_base("not-a-rels-file"), None);
    }

    #[test]
    fn macro_content_types_are_recognised() {
        assert!(is_macro_type(
            "application/vnd.ms-word.document.macroEnabled.main+xml"
        ));
        assert!(!is_macro_type(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"
        ));
    }
}

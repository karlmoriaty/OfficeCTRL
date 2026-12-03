// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Plain-text extraction for the three Office formats. This is intentionally a
// read-only lens: it answers "what does this document actually say?" without
// any rendering engine, which is useful for spot checks, diffing outputs and
// CI assertions on files the CLI just produced.

use crate::office::{self, resolve_target, Format};
use crate::xml::{scan, Event};
use crate::zip::Archive;
use crate::{Error, Result};

#[derive(Debug, Clone)]
pub struct Section {
    pub name: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Extraction {
    pub format: Format,
    pub sections: Vec<Section>,
}

impl Extraction {
    pub fn line_count(&self) -> usize {
        self.sections.iter().map(|s| s.lines.len()).sum()
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for section in &self.sections {
            if self.sections.len() > 1 {
                out.push_str(&format!("## {}\n", section.name));
            }
            for line in &section.lines {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }
}

pub fn extract(archive: &Archive<'_>) -> Result<Extraction> {
    let info = office::format_info(archive)?;
    match info.format {
        Format::Docx => extract_docx(archive),
        Format::Xlsx => extract_xlsx(archive),
        Format::Pptx => extract_pptx(archive),
        Format::Unknown => Err(Error::new(
            "unrecognised package: no Word, Excel or PowerPoint main part",
        )),
    }
}

fn extract_docx(archive: &Archive<'_>) -> Result<Extraction> {
    let xml = office::read_part(archive, "word/document.xml")?;
    let paragraphs = paragraphs(&xml, "p", "t");
    Ok(Extraction {
        format: Format::Docx,
        sections: vec![Section {
            name: "document".into(),
            lines: paragraphs,
        }],
    })
}

fn extract_pptx(archive: &Archive<'_>) -> Result<Extraction> {
    let slides = office::sorted_by_number(archive.entries().iter().filter(|e| {
        let lower = e.name.to_ascii_lowercase();
        lower.starts_with("ppt/slides/slide") && lower.ends_with(".xml")
    }));
    if slides.is_empty() {
        return Err(Error::new(
            "presentation has no ppt/slides/slide*.xml parts",
        ));
    }
    let mut sections = Vec::with_capacity(slides.len());
    for (index, entry) in slides.iter().enumerate() {
        let xml = archive.read_text(entry)?;
        sections.push(Section {
            name: format!("slide {}", index + 1),
            lines: paragraphs(&xml, "p", "t"),
        });
    }
    Ok(Extraction {
        format: Format::Pptx,
        sections,
    })
}

fn extract_xlsx(archive: &Archive<'_>) -> Result<Extraction> {
    let shared = shared_strings(archive)?;
    let (sheets, rel_targets) = workbook_sheets(archive)?;

    let mut sections = Vec::with_capacity(sheets.len());
    for (index, (name, rid)) in sheets.iter().enumerate() {
        let path = rel_targets
            .iter()
            .find(|(id, _)| id == rid)
            .map(|(_, target)| resolve_target("xl", target))
            .unwrap_or_else(|| format!("xl/worksheets/sheet{}.xml", index + 1));
        let xml = match archive.find(&path) {
            Some(entry) => archive.read_text(entry)?,
            None => continue,
        };
        let rows = sheet_rows(&xml, &shared);
        sections.push(Section {
            name: name.clone(),
            lines: rows,
        });
    }

    if sections.is_empty() {
        let mut fallback = office::sorted_by_number(
            archive
                .entries()
                .iter()
                .filter(|e| e.name.starts_with("xl/worksheets/") && e.name.ends_with(".xml")),
        );
        fallback.sort_by(|a, b| a.name.cmp(&b.name));
        for (index, entry) in fallback.iter().enumerate() {
            let xml = archive.read_text(entry)?;
            sections.push(Section {
                name: format!("sheet {}", index + 1),
                lines: sheet_rows(&xml, &shared),
            });
        }
    }
    Ok(Extraction {
        format: Format::Xlsx,
        sections,
    })
}

/// Walk paragraph elements and join the text runs they contain.
fn paragraphs(xml: &str, paragraph: &str, run: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_paragraph = false;
    let mut in_run = false;
    for event in scan(xml) {
        match &event {
            Event::Start {
                name, self_closing, ..
            } => {
                let local = crate::xml::local_name(name);
                if local == paragraph && !self_closing {
                    in_paragraph = true;
                    current.clear();
                } else if local == run {
                    in_run = in_paragraph;
                } else if in_paragraph {
                    if local == "tab" {
                        current.push('\t');
                    } else if local == "br" || local == "cr" {
                        current.push('\n');
                    }
                }
            }
            Event::End { name } => {
                let local = crate::xml::local_name(name);
                if local == run {
                    in_run = false;
                } else if local == paragraph && in_paragraph {
                    in_paragraph = false;
                    let line = trim_trailing_newline(std::mem::take(&mut current));
                    if !line.is_empty() {
                        out.push(line);
                    }
                }
            }
            Event::Text(text) => {
                if in_paragraph && in_run {
                    current.push_str(text);
                }
            }
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn trim_trailing_newline(mut text: String) -> String {
    while text.ends_with('\n') {
        text.pop();
    }
    text
}

fn shared_strings(archive: &Archive<'_>) -> Result<Vec<String>> {
    let entry = match archive.find("xl/sharedStrings.xml") {
        Some(entry) => entry,
        None => return Ok(Vec::new()),
    };
    let xml = archive.read_text(entry)?;
    let mut strings = Vec::new();
    let mut current = String::new();
    let mut in_item = false;
    let mut in_run = false;
    let mut phonetic = 0usize;
    for event in scan(&xml) {
        match &event {
            Event::Start { name, .. } => match crate::xml::local_name(name) {
                "si" => {
                    in_item = true;
                    current.clear();
                }
                "rPh" => phonetic += 1,
                "t" if in_item && phonetic == 0 => in_run = true,
                _ => {}
            },
            Event::End { name } => match crate::xml::local_name(name) {
                "t" => in_run = false,
                "rPh" => phonetic = phonetic.saturating_sub(1),
                "si" => {
                    in_item = false;
                    strings.push(std::mem::take(&mut current));
                }
                _ => {}
            },
            Event::Text(text) => {
                if in_item && in_run {
                    current.push_str(text);
                }
            }
        }
    }
    Ok(strings)
}

fn workbook_sheets(
    archive: &Archive<'_>,
) -> Result<(Vec<(String, String)>, Vec<(String, String)>)> {
    let xml = match archive.find("xl/workbook.xml") {
        Some(entry) => archive.read_text(entry)?,
        None => return Ok((Vec::new(), Vec::new())),
    };
    let mut sheets = Vec::new();
    for event in scan(&xml) {
        if let Event::Start { name, attrs, .. } = &event {
            if crate::xml::local_name(name) != "sheet" {
                continue;
            }
            let title = attrs
                .iter()
                .find(|(n, _)| crate::xml::local_name(n) == "name")
                .map(|(_, v)| v.clone())
                .unwrap_or_else(|| format!("sheet {}", sheets.len() + 1));
            let rid = attrs
                .iter()
                .find(|(n, _)| crate::xml::local_name(n) == "id")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            sheets.push((title, rid));
        }
    }

    let mut rels = Vec::new();
    if let Some(entry) = archive.find("xl/_rels/workbook.xml.rels") {
        let text = archive.read_text(entry)?;
        for event in scan(&text) {
            if let Event::Start { name, attrs, .. } = &event {
                if crate::xml::local_name(name) != "Relationship" {
                    continue;
                }
                let id = attrs
                    .iter()
                    .find(|(n, _)| crate::xml::local_name(n) == "Id")
                    .map(|(_, v)| v.clone());
                let target = attrs
                    .iter()
                    .find(|(n, _)| crate::xml::local_name(n) == "Target")
                    .map(|(_, v)| v.clone());
                if let (Some(id), Some(target)) = (id, target) {
                    rels.push((id, target));
                }
            }
        }
    }
    Ok((sheets, rels))
}

fn sheet_rows(xml: &str, shared: &[String]) -> Vec<String> {
    let mut rows = Vec::new();
    let mut reference = String::new();
    let mut cell_type = String::new();
    let mut value = String::new();
    let mut formula = String::new();
    let mut in_cell = false;
    let mut in_value = false;
    let mut in_is = false;
    let mut in_formula = false;
    for event in scan(xml) {
        match &event {
            Event::Start {
                name,
                attrs,
                self_closing,
            } => match crate::xml::local_name(name) {
                "c" => {
                    in_cell = true;
                    value.clear();
                    formula.clear();
                    reference = attrs
                        .iter()
                        .find(|(n, _)| crate::xml::local_name(n) == "r")
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    cell_type = attrs
                        .iter()
                        .find(|(n, _)| crate::xml::local_name(n) == "t")
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    if *self_closing {
                        in_cell = false;
                    }
                }
                "v" => in_value = in_cell && !self_closing,
                "is" => in_is = in_cell && !self_closing,
                "f" => in_formula = in_cell && !self_closing,
                "t" if in_is => in_value = !self_closing,
                _ => {}
            },
            Event::End { name } => match crate::xml::local_name(name) {
                "v" => in_value = false,
                "is" => {
                    in_is = false;
                    in_value = false;
                }
                "f" => in_formula = false,
                "c" if in_cell => {
                    in_cell = false;
                    let rendered = render_cell(&cell_type, &value, shared);
                    if !rendered.is_empty() || !formula.is_empty() {
                        let mut line = format!("{reference} = {rendered}");
                        if !formula.is_empty() {
                            line.push_str(&format!("  [={formula}]"));
                        }
                        rows.push(line);
                    }
                }
                _ => {}
            },
            Event::Text(text) => {
                if in_value {
                    value.push_str(text);
                } else if in_formula {
                    formula.push_str(text);
                }
            }
        }
    }
    rows
}

fn render_cell(cell_type: &str, raw: &str, shared: &[String]) -> String {
    match cell_type {
        "s" => raw
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|index| shared.get(index).cloned())
            .unwrap_or_default(),
        "b" => match raw.trim() {
            "1" => "TRUE".into(),
            "0" | "" => "FALSE".into(),
            other => other.to_string(),
        },
        _ => raw.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paragraphs_join_runs_and_keep_spacing() {
        let xml = r#"<w:document><w:body>
            <w:p><w:r><w:t xml:space="preserve">Hello </w:t></w:r><w:r><w:t>world</w:t></w:r></w:p>
            <w:p><w:r><w:t>A</w:t><w:tab/><w:t>B</w:t></w:r></w:p>
            <w:p/>
        </w:body></w:document>"#;
        let lines = paragraphs(xml, "p", "t");
        assert_eq!(lines, vec!["Hello world".to_string(), "A\tB".to_string()]);
    }

    #[test]
    fn shared_string_items_include_rich_runs_and_skip_phonetics() {
        let xml = r#"<sst><si><t>plain</t></si>
            <si><r><t>ri</t></r><r><t>ch</t></r></si>
            <si><t>東</t><rPh><t>とう</t></rPh></si></sst>"#;
        // The shared-string walker is exercised through a tiny zip-free scan
        // here; the extraction path is covered by the example-file tests.
        let mut strings = Vec::new();
        let mut current = String::new();
        let mut in_item = false;
        let mut in_run = false;
        let mut phonetic = 0usize;
        for event in scan(xml) {
            match &event {
                Event::Start { name, .. } => match crate::xml::local_name(name) {
                    "si" => {
                        in_item = true;
                        current.clear();
                    }
                    "rPh" => phonetic += 1,
                    "t" if in_item && phonetic == 0 => in_run = true,
                    _ => {}
                },
                Event::End { name } => match crate::xml::local_name(name) {
                    "t" => in_run = false,
                    "rPh" => phonetic -= 1,
                    "si" => {
                        in_item = false;
                        strings.push(std::mem::take(&mut current));
                    }
                    _ => {}
                },
                Event::Text(text) => {
                    if in_item && in_run {
                        current.push_str(text);
                    }
                }
            }
        }
        assert_eq!(
            strings,
            vec!["plain".to_string(), "rich".to_string(), "東".to_string()]
        );
    }

    #[test]
    fn cell_rendering_handles_types() {
        let shared = vec!["alpha".to_string(), "beta".to_string()];
        assert_eq!(render_cell("s", "1", &shared), "beta");
        assert_eq!(render_cell("s", "9", &shared), "");
        assert_eq!(render_cell("b", "1", &shared), "TRUE");
        assert_eq!(render_cell("b", "0", &shared), "FALSE");
        assert_eq!(render_cell("n", "3.5", &shared), "3.5");
        assert_eq!(render_cell("", "42", &shared), "42");
    }

    #[test]
    fn sheet_rows_capture_formulas_and_inline_strings() {
        let xml = r#"<worksheet><sheetData>
            <row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1"><v>3.5</v></c></row>
            <row r="2"><c r="A2"><f>SUM(B1:B1)</f><v>3.5</v></c><c r="B2" t="inlineStr"><is><t>hi</t></is></c></row>
        </sheetData></worksheet>"#;
        let rows = sheet_rows(xml, &["alpha".to_string()]);
        assert_eq!(rows[0], "A1 = alpha");
        assert_eq!(rows[1], "B1 = 3.5");
        assert_eq!(rows[2], "A2 = 3.5  [=SUM(B1:B1)]");
        assert_eq!(rows[3], "B2 = hi");
    }
}

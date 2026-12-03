// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Line-level comparison of two extractions. This answers "what changed
// between these two documents?" with the same read-only lens as `text`, so an
// agent can confirm an edit landed without re-reading both files whole.

use crate::office::Format;
use crate::text::Extraction;
use crate::{Error, Result};

/// One side of a changed line. Unchanged lines are skipped: the report is a
/// change list, not a context window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Removed(String),
    Added(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    /// Present on both sides and compared line by line.
    Matched,
    /// Only on the old side; every line counts as removed.
    OnlyOld,
    /// Only on the new side; every line counts as added.
    OnlyNew,
}

#[derive(Debug, Clone)]
pub struct SectionDiff {
    pub name: String,
    pub kind: SectionKind,
    pub added: usize,
    pub removed: usize,
    pub changes: Vec<Change>,
}

impl SectionDiff {
    pub fn identical(&self) -> bool {
        self.kind == SectionKind::Matched && self.added == 0 && self.removed == 0
    }
}

#[derive(Debug, Clone)]
pub struct Diff {
    pub format: Format,
    pub sections: Vec<SectionDiff>,
}

impl Diff {
    pub fn added(&self) -> usize {
        self.sections.iter().map(|s| s.added).sum()
    }

    pub fn removed(&self) -> usize {
        self.sections.iter().map(|s| s.removed).sum()
    }

    pub fn identical(&self) -> bool {
        self.sections.iter().all(SectionDiff::identical)
    }

    pub fn changed_sections(&self) -> usize {
        self.sections.iter().filter(|s| !s.identical()).count()
    }
}

/// Sections line up by name — the document name for docx, the sheet name for
/// xlsx and `slide N` for pptx — so inserted or deleted sheets/slides are
/// reported structurally instead of as one giant rewrite.
pub fn between(old: &Extraction, new: &Extraction) -> Result<Diff> {
    if old.format != new.format {
        return Err(Error::new(format!(
            "cannot diff {} against {}: formats differ",
            old.format.name(),
            new.format.name()
        )));
    }

    let mut used = vec![false; old.sections.len()];
    let mut sections = Vec::with_capacity(new.sections.len().max(old.sections.len()));
    for section in &new.sections {
        let matched = old
            .sections
            .iter()
            .enumerate()
            .find(|(index, candidate)| !used[*index] && candidate.name == section.name)
            .map(|(index, _)| index);
        match matched {
            Some(index) => {
                used[index] = true;
                let previous = &old.sections[index];
                let mut changes = Vec::new();
                diff_lines(&previous.lines, &section.lines, &mut changes);
                let (added, removed) = count(&changes);
                sections.push(SectionDiff {
                    name: section.name.clone(),
                    kind: SectionKind::Matched,
                    added,
                    removed,
                    changes,
                });
            }
            None => sections.push(SectionDiff {
                name: section.name.clone(),
                kind: SectionKind::OnlyNew,
                added: section.lines.len(),
                removed: 0,
                changes: section.lines.iter().cloned().map(Change::Added).collect(),
            }),
        }
    }
    for (index, section) in old.sections.iter().enumerate() {
        if used[index] {
            continue;
        }
        sections.push(SectionDiff {
            name: section.name.clone(),
            kind: SectionKind::OnlyOld,
            added: 0,
            removed: section.lines.len(),
            changes: section.lines.iter().cloned().map(Change::Removed).collect(),
        });
    }

    Ok(Diff {
        format: new.format,
        sections,
    })
}

fn count(changes: &[Change]) -> (usize, usize) {
    let mut added = 0;
    let mut removed = 0;
    for change in changes {
        match change {
            Change::Added(_) => added += 1,
            Change::Removed(_) => removed += 1,
        }
    }
    (added, removed)
}

/// Longest-common-subsequence diff. The DP table is quadratic, so a pair of
/// very different large sections falls back to "replace everything" rather
/// than allocating an unreasonable table — the counts are still right.
const DP_CELL_LIMIT: usize = 4_000_000;

fn diff_lines(old: &[String], new: &[String], out: &mut Vec<Change>) {
    let mut prefix = 0;
    while prefix < old.len() && prefix < new.len() && old[prefix] == new[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old.len() - prefix
        && suffix < new.len() - prefix
        && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let old_mid = &old[prefix..old.len() - suffix];
    let new_mid = &new[prefix..new.len() - suffix];
    let (n, m) = (old_mid.len(), new_mid.len());

    if n.saturating_mul(m) > DP_CELL_LIMIT {
        out.extend(old_mid.iter().cloned().map(Change::Removed));
        out.extend(new_mid.iter().cloned().map(Change::Added));
        return;
    }

    let mut table = vec![0u32; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[at(i, j)] = if old_mid[i] == new_mid[j] {
                table[at(i + 1, j + 1)] + 1
            } else {
                table[at(i + 1, j)].max(table[at(i, j + 1)])
            };
        }
    }

    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if old_mid[i] == new_mid[j] {
            i += 1;
            j += 1;
        } else if table[at(i + 1, j)] >= table[at(i, j + 1)] {
            out.push(Change::Removed(old_mid[i].clone()));
            i += 1;
        } else {
            out.push(Change::Added(new_mid[j].clone()));
            j += 1;
        }
    }
    out.extend(old_mid[i..].iter().cloned().map(Change::Removed));
    out.extend(new_mid[j..].iter().cloned().map(Change::Added));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::{Extraction, Section};

    fn extraction(format: Format, sections: Vec<(&str, Vec<&str>)>) -> Extraction {
        Extraction {
            format,
            sections: sections
                .into_iter()
                .map(|(name, lines)| Section {
                    name: name.to_string(),
                    lines: lines.into_iter().map(str::to_string).collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn identical_documents_have_no_changes() {
        let doc = extraction(Format::Docx, vec![("document", vec!["one", "two"])]);
        let diff = between(&doc, &doc).unwrap();
        assert!(diff.identical());
        assert_eq!(diff.added(), 0);
        assert_eq!(diff.removed(), 0);
        assert_eq!(diff.changed_sections(), 0);
    }

    #[test]
    fn reports_added_and_removed_lines_in_order() {
        let old = extraction(Format::Docx, vec![("document", vec!["keep", "drop", "tail"])]);
        let new = extraction(Format::Docx, vec![("document", vec!["keep", "add", "tail"])]);
        let diff = between(&old, &new).unwrap();
        assert!(!diff.identical());
        assert_eq!(diff.added(), 1);
        assert_eq!(diff.removed(), 1);
        assert_eq!(
            diff.sections[0].changes,
            vec![Change::Removed("drop".into()), Change::Added("add".into())]
        );
    }

    #[test]
    fn trims_common_prefix_and_suffix() {
        let old = extraction(
            Format::Docx,
            vec![("document", vec!["a", "b", "c", "d", "e"])],
        );
        let new = extraction(
            Format::Docx,
            vec![("document", vec!["a", "b", "X", "d", "e"])],
        );
        let diff = between(&old, &new).unwrap();
        assert_eq!(diff.sections[0].changes.len(), 2);
        assert_eq!(diff.sections[0].added, 1);
        assert_eq!(diff.sections[0].removed, 1);
    }

    #[test]
    fn matches_sections_by_name_and_flags_structural_changes() {
        let old = extraction(
            Format::Xlsx,
            vec![("Alpha", vec!["x"]), ("Beta", vec!["y"])],
        );
        let new = extraction(
            Format::Xlsx,
            vec![("Alpha", vec!["x"]), ("Gamma", vec!["z"])],
        );
        let diff = between(&old, &new).unwrap();
        assert!(!diff.identical());
        assert_eq!(diff.sections[0].kind, SectionKind::Matched);
        assert_eq!(diff.sections[1].kind, SectionKind::OnlyNew);
        assert_eq!(diff.sections[2].kind, SectionKind::OnlyOld);
        assert_eq!(diff.sections[1].added, 1);
        assert_eq!(diff.sections[2].removed, 1);
    }

    #[test]
    fn rejects_mixed_formats() {
        let docx = extraction(Format::Docx, vec![("document", vec!["x"])]);
        let pptx = extraction(Format::Pptx, vec![("slide 1", vec!["x"])]);
        let error = between(&docx, &pptx).unwrap_err();
        assert!(error.message.contains("formats differ"));
    }

    #[test]
    fn handles_empty_sections() {
        let old = extraction(Format::Pptx, vec![("slide 1", vec![])]);
        let new = extraction(Format::Pptx, vec![("slide 1", vec!["t"])]);
        let diff = between(&old, &new).unwrap();
        assert_eq!(diff.added(), 1);
        assert_eq!(diff.removed(), 0);
    }
}

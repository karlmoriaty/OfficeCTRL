// Copyright 2026 OfficeCTRL (https://github.com/karlmoriaty/OfficeCTRL)
// SPDX-License-Identifier: Apache-2.0
//
// Runs the inspector against the documents committed under examples/, so the
// ZIP/DEFLATE/XML stack is exercised on real Office output produced by the
// product rather than on synthetic fixtures.

use officectrl_ooxml::diff;
use officectrl_ooxml::office::{self, Format};
use officectrl_ooxml::text;
use officectrl_ooxml::zip::Archive;
use std::path::PathBuf;

fn example(relative: &str) -> Vec<u8> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("..");
    path.push("..");
    path.push("examples");
    path.push(relative);
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

#[test]
fn word_document_extracts_text() {
    let bytes = example("word/tables.docx");
    let archive = Archive::open(&bytes).expect("zip");
    let inspection = office::inspect(&archive).expect("inspect");
    assert_eq!(inspection.format, Format::Docx);
    assert!(inspection.macro_enabled == false);
    assert!(
        office::verify(&archive).expect("verify").is_empty(),
        "clean package"
    );

    let extraction = text::extract(&archive).expect("text");
    assert_eq!(extraction.format, Format::Docx);
    assert!(extraction.line_count() > 0, "document has no paragraphs");
    assert!(extraction.text().contains('\n'));
}

#[test]
fn workbook_extracts_rows_and_formulas() {
    let bytes = example("excel/cell-formatting.xlsx");
    let archive = Archive::open(&bytes).expect("zip");
    let inspection = office::inspect(&archive).expect("inspect");
    assert_eq!(inspection.format, Format::Xlsx);
    assert!(archive.find("xl/workbook.xml").is_some());
    assert!(
        office::verify(&archive).expect("verify").is_empty(),
        "clean package"
    );

    let extraction = text::extract(&archive).expect("text");
    assert!(extraction.line_count() > 0);
    let rendered = extraction.text();
    assert!(
        rendered.contains(" = "),
        "expected rendered cell lines, got {rendered:?}"
    );
}

#[test]
fn presentation_lists_slides_in_order() {
    let bytes = example("Alien_Guide.pptx");
    let archive = Archive::open(&bytes).expect("zip");
    let inspection = office::inspect(&archive).expect("inspect");
    assert_eq!(inspection.format, Format::Pptx);
    assert!(
        office::verify(&archive).expect("verify").is_empty(),
        "clean package"
    );

    let extraction = text::extract(&archive).expect("text");
    assert!(!extraction.sections.is_empty(), "no slides");
    assert_eq!(extraction.sections[0].name, "slide 1");
    let slide_numbers: Vec<_> = extraction.sections.iter().map(|s| s.name.clone()).collect();
    assert!(slide_numbers.windows(2).all(|w| w[0] != w[1]));
}

#[test]
fn diff_marks_identical_and_changed_documents() {
    let bytes = example("word/tables.docx");
    let archive = Archive::open(&bytes).expect("zip");
    let extraction = text::extract(&archive).expect("text");

    let same = diff::between(&extraction, &extraction).expect("diff");
    assert!(same.identical());
    assert_eq!(same.added(), 0);

    let other_bytes = example("word/numbering.docx");
    let other_archive = Archive::open(&other_bytes).expect("zip");
    let other = text::extract(&other_archive).expect("text");
    let changed = diff::between(&extraction, &other).expect("diff");
    assert!(!changed.identical());
    assert!(changed.added() > 0 && changed.removed() > 0);
}

#[test]
fn diff_aligns_sheets_by_name_and_rejects_mixed_formats() {
    let docx_bytes = example("word/tables.docx");
    let docx_archive = Archive::open(&docx_bytes).expect("zip");
    let docx = text::extract(&docx_archive).expect("text");

    let xlsx_bytes = example("excel/cell-formatting.xlsx");
    let xlsx_archive = Archive::open(&xlsx_bytes).expect("zip");
    let xlsx = text::extract(&xlsx_archive).expect("text");

    let sheet_diff = diff::between(&xlsx, &xlsx).expect("diff");
    assert!(sheet_diff.sections.iter().all(|s| s.kind == diff::SectionKind::Matched));
    assert!(sheet_diff.sections.iter().any(|s| s.name == "Sheet1"));

    let error = diff::between(&docx, &xlsx).expect_err("mixed formats");
    assert!(error.message.contains("formats differ"));
}

#[test]
fn truncated_package_is_rejected_not_panicked() {
    let mut bytes = example("excel/cell-formatting.xlsx");
    bytes.truncate(bytes.len() / 2);
    // Either the archive fails to open or individual entries fail CRC/read;
    // both are clean errors and neither may panic.
    if let Ok(archive) = Archive::open(&bytes) {
        let _ = office::verify(&archive);
    }
}

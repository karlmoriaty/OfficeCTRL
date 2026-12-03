// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Zero-dependency reader for Office Open XML packages.
//
// A .docx/.xlsx/.pptx file is a ZIP archive of XML parts, so this crate ships
// its own DEFLATE decoder, ZIP central-directory reader, minimal XML event
// scanner and per-format text extraction. That makes it usable anywhere the
// CLI runs (including a bare CI container) without pulling in a compression
// library, and it gives the repository an independent way to look *inside* a
// document the CLI produced.

pub mod diff;
pub mod inflate;
pub mod office;
pub mod report;
pub mod text;
pub mod xml;
pub mod zip;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shared error type: every layer reports a human-readable reason plus the
/// operation that failed, which is what the CLI prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub message: String,
}

impl Error {
    pub fn new(message: impl Into<String>) -> Error {
        Error {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Reject archives that would expand beyond this many bytes in total unless a
/// caller overrides the limit; a small "zip bomb" guard for untrusted input.
pub const DEFAULT_EXPANSION_LIMIT: usize = 512 * 1024 * 1024;

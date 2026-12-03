// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Spreadsheet error values. Excel has a fixed, closed set of error literals;
// we model them as an enum so that comparison, propagation and display are
// exhaustive rather than stringly-typed.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrCode {
    Div0,
    Value,
    Name,
    Num,
    Ref,
    NA,
    Null,
    Circular,
}

impl ErrCode {
    pub fn literal(self) -> &'static str {
        match self {
            ErrCode::Div0 => "#DIV/0!",
            ErrCode::Value => "#VALUE!",
            ErrCode::Name => "#NAME?",
            ErrCode::Num => "#NUM!",
            ErrCode::Ref => "#REF!",
            ErrCode::NA => "#N/A",
            ErrCode::Null => "#NULL!",
            ErrCode::Circular => "#CIRCULAR!",
        }
    }

    /// Parse an error literal. `#N/A` must win over `#N` prefixes; callers
    /// slice the whole literal so exact matching is sufficient.
    pub fn from_literal(s: &str) -> Option<ErrCode> {
        match s.to_ascii_uppercase().as_str() {
            "#DIV/0!" => Some(ErrCode::Div0),
            "#VALUE!" => Some(ErrCode::Value),
            "#NAME?" => Some(ErrCode::Name),
            "#NUM!" => Some(ErrCode::Num),
            "#REF!" => Some(ErrCode::Ref),
            "#N/A" => Some(ErrCode::NA),
            "#NULL!" => Some(ErrCode::Null),
            "#CIRCULAR!" | "#CIRC!" => Some(ErrCode::Circular),
            _ => None,
        }
    }
}

/// An error value carried through evaluation. The optional message is for the
/// CLI's diagnostics only; it never takes part in equality or conformance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpError {
    pub code: ErrCode,
    pub message: Option<&'static str>,
}

impl SpError {
    pub const fn new(code: ErrCode) -> SpError {
        SpError {
            code,
            message: None,
        }
    }

    pub const fn with(code: ErrCode, message: &'static str) -> SpError {
        SpError {
            code,
            message: Some(message),
        }
    }

    pub const fn div0() -> SpError {
        SpError::new(ErrCode::Div0)
    }
    pub const fn value() -> SpError {
        SpError::new(ErrCode::Value)
    }
    pub const fn name() -> SpError {
        SpError::with(ErrCode::Name, "unknown function or name")
    }
    pub const fn num() -> SpError {
        SpError::new(ErrCode::Num)
    }
    pub const fn reference() -> SpError {
        SpError::new(ErrCode::Ref)
    }
    pub const fn na() -> SpError {
        SpError::new(ErrCode::NA)
    }
    pub const fn circular() -> SpError {
        SpError::new(ErrCode::Circular)
    }
}

impl fmt::Display for SpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code.literal())
    }
}

impl std::error::Error for SpError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals_round_trip() {
        for code in [
            ErrCode::Div0,
            ErrCode::Value,
            ErrCode::Name,
            ErrCode::Num,
            ErrCode::Ref,
            ErrCode::NA,
            ErrCode::Null,
            ErrCode::Circular,
        ] {
            assert_eq!(ErrCode::from_literal(code.literal()), Some(code));
        }
    }

    #[test]
    fn literal_matching_is_case_insensitive() {
        assert_eq!(ErrCode::from_literal("#div/0!"), Some(ErrCode::Div0));
        assert_eq!(ErrCode::from_literal("#n/a"), Some(ErrCode::NA));
    }

    #[test]
    fn unknown_literal_is_none() {
        assert_eq!(ErrCode::from_literal("#WHAT?"), None);
        assert_eq!(ErrCode::from_literal(""), None);
    }

    #[test]
    fn display_matches_excel() {
        assert_eq!(SpError::na().to_string(), "#N/A");
        assert_eq!(SpError::name().to_string(), "#NAME?");
    }
}

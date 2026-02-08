/// Severity level of a g++ diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

/// A source location as reported by g++ (all 1-based).
#[derive(Debug, Clone)]
pub struct Location {
    pub file: String,
    pub line: usize,
    pub column: usize,
}

/// A single diagnostic message parsed from g++ output.
#[derive(Debug, Clone)]
pub struct RawDiagnostic {
    pub location: Location,
    pub severity: Severity,
    pub message: String,
    /// Optional warning flag, e.g. "-Wunused-variable"
    pub flag: Option<String>,
}

/// A group of related diagnostics: one primary error/warning
/// followed by zero or more notes, preceded by context lines.
#[derive(Debug, Clone)]
pub struct DiagnosticGroup {
    /// Context lines like "In function 'foo()':"
    pub contexts: Vec<String>,
    /// The primary error or warning
    pub primary: RawDiagnostic,
    /// Subsequent notes belonging to this group
    pub notes: Vec<RawDiagnostic>,
}

/// Result of parsing all g++ stderr output.
pub struct ParseResult {
    /// Successfully parsed diagnostic groups
    pub groups: Vec<DiagnosticGroup>,
    /// Lines that could not be parsed (printed raw as fallback)
    pub unparsed_lines: Vec<String>,
}

/// Language for rewritten error messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

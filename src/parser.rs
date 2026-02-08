use regex::Regex;
use std::sync::LazyLock;

use crate::types::*;

static RE_DIAGNOSTIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(.+?):(\d+):(\d+):\s+(error|warning|note):\s+(.+)$").unwrap()
});

static RE_CONTEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(.+?):\s+(In .+):$").unwrap()
});

static RE_INCLUDE_CHAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^In file included from (.+?):(\d+).*:$").unwrap()
});

static RE_SOURCE_SNIPPET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*\d*\s*\|.*$").unwrap()
});

static RE_MARKER_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*\|.*[\^~].*$").unwrap()
});

/// Extract a trailing warning flag like `[-Wunused-variable]` from a message.
/// Returns (cleaned_message, optional_flag).
fn extract_flag(message: &str) -> (String, Option<String>) {
    if let Some(start) = message.rfind(" [-W") {
        if message.ends_with(']') {
            let flag = &message[start + 2..message.len() - 1]; // "-Wfoo"
            let cleaned = message[..start].to_string();
            return (cleaned, Some(flag.to_string()));
        }
    }
    (message.to_string(), None)
}

fn parse_diagnostic_line(caps: &regex::Captures) -> RawDiagnostic {
    let file = caps[1].to_string();
    let line: usize = caps[2].parse().unwrap_or(0);
    let column: usize = caps[3].parse().unwrap_or(0);
    let raw_message = caps[5].to_string();

    let (message, flag) = extract_flag(&raw_message);

    let severity = match &caps[4] {
        "error" => Severity::Error,
        "warning" => Severity::Warning,
        _ => Severity::Note,
    };

    RawDiagnostic {
        location: Location { file, line, column },
        severity,
        message,
        flag,
    }
}

/// Parse g++ stderr into structured diagnostic groups.
///
/// Uses a state machine: error/warning lines start a new group, note lines
/// append to the current group, context lines accumulate until the next
/// primary diagnostic, and source snippets / marker lines are silently skipped.
pub fn parse_gcc_output(stderr: &str) -> ParseResult {
    let mut groups: Vec<DiagnosticGroup> = Vec::new();
    let mut unparsed_lines: Vec<String> = Vec::new();

    // Pending context lines that haven't been attached to a group yet.
    let mut pending_contexts: Vec<String> = Vec::new();

    for line in stderr.lines() {
        // Skip empty lines.
        if line.trim().is_empty() {
            continue;
        }

        // Skip source snippet lines (e.g. "   42 | int x = ...").
        if RE_SOURCE_SNIPPET.is_match(line) {
            continue;
        }

        // Skip marker / caret lines (e.g. "      |     ^~~~").
        if RE_MARKER_LINE.is_match(line) {
            continue;
        }

        // Context lines like "foo.cpp: In function 'int main()':".
        if RE_CONTEXT.is_match(line) {
            pending_contexts.push(line.to_string());
            continue;
        }

        // Include chain lines like "In file included from header.h:1:".
        if RE_INCLUDE_CHAIN.is_match(line) {
            pending_contexts.push(line.to_string());
            continue;
        }

        // Diagnostic lines: error, warning, or note.
        if let Some(caps) = RE_DIAGNOSTIC.captures(line) {
            let diag = parse_diagnostic_line(&caps);

            match diag.severity {
                Severity::Error | Severity::Warning => {
                    // Start a new group.
                    let group = DiagnosticGroup {
                        contexts: std::mem::take(&mut pending_contexts),
                        primary: diag,
                        notes: Vec::new(),
                    };
                    groups.push(group);
                }
                Severity::Note => {
                    // Append to the most recent group if one exists.
                    if let Some(current) = groups.last_mut() {
                        current.notes.push(diag);
                    } else {
                        // Orphan note with no parent group — treat as
                        // a standalone group so it is not silently lost.
                        let group = DiagnosticGroup {
                            contexts: std::mem::take(&mut pending_contexts),
                            primary: diag,
                            notes: Vec::new(),
                        };
                        groups.push(group);
                    }
                }
            }
            continue;
        }

        // Anything else is unparsed.
        unparsed_lines.push(line.to_string());
    }

    ParseResult {
        groups,
        unparsed_lines,
    }
}
use std::collections::HashMap;
use std::fs;
use std::io;

use ariadne::{ColorGenerator, Config, IndexType, Label, Report, ReportKind, sources};

use crate::types::*;

/// Collect all unique filenames referenced in the diagnostic groups
/// and read their contents from disk. Files that cannot be read are
/// silently skipped.
pub fn load_referenced_files(groups: &[DiagnosticGroup]) -> HashMap<String, String> {
    let mut files = HashMap::new();
    for group in groups {
        let primary_file = &group.primary.location.file;
        if !files.contains_key(primary_file) {
            if let Ok(content) = fs::read_to_string(primary_file) {
                files.insert(primary_file.clone(), content);
            }
        }
        for note in &group.notes {
            let note_file = &note.location.file;
            if !files.contains_key(note_file) {
                if let Ok(content) = fs::read_to_string(note_file) {
                    files.insert(note_file.clone(), content);
                }
            }
        }
    }
    files
}

/// Convert a 1-based line and column to a byte offset within `source`.
/// Returns `None` if the line number is out of range.
fn byte_offset(source: &str, line: usize, column: usize) -> Option<usize> {
    if line == 0 {
        return None;
    }
    let mut offset = 0;
    for (i, src_line) in source.lines().enumerate() {
        if i + 1 == line {
            let col = if column == 0 { 0 } else { column - 1 };
            let clamped = col.min(src_line.len());
            return Some(offset + clamped);
        }
        offset += src_line.len() + 1; // +1 for the newline byte
    }
    None
}

/// Compute a span `(filename, byte_range)` at the given location.
/// Uses owned `String` for the filename to satisfy ariadne's `'static` requirement.
/// Returns `None` if the source file is missing or the offset is invalid.
fn location_span(
    loc: &Location,
    file_contents: &HashMap<String, String>,
) -> Option<(String, std::ops::Range<usize>)> {
    let source = file_contents.get(&loc.file)?;
    let start = byte_offset(source, loc.line, loc.column)?;
    let end = (start + 1).min(source.len());
    Some((loc.file.clone(), start..end))
}

/// Render all diagnostic groups to stderr using ariadne.
pub fn render_diagnostics(
    groups: &[DiagnosticGroup],
    file_contents: &HashMap<String, String>,
) -> io::Result<()> {
    let config = Config::default().with_index_type(IndexType::Byte);
    let mut cache = sources(
        file_contents
            .iter()
            .map(|(k, v)| (k.clone(), v.as_str())),
    );

    for group in groups {
        let kind = match group.primary.severity {
            Severity::Error => ReportKind::Error,
            Severity::Warning => ReportKind::Warning,
            Severity::Note => ReportKind::Advice,
        };

        let primary_span = match location_span(&group.primary.location, file_contents) {
            Some(span) => span,
            None => {
                // Cannot locate source -- fall back to raw text on stderr.
                eprintln!("{}", group.primary.message);
                continue;
            }
        };

        let mut colors = ColorGenerator::new();
        let primary_color = colors.next();

        let mut builder = Report::build(kind, primary_span.clone())
            .with_config(config.clone())
            .with_message(&group.primary.message)
            .with_label(
                Label::new(primary_span)
                    .with_message(&group.primary.message)
                    .with_color(primary_color),
            );

        // Attach notes as labels when source is available, otherwise as
        // textual notes on the report.
        for note in &group.notes {
            if let Some(note_span) = location_span(&note.location, file_contents) {
                let c = colors.next();
                builder = builder.with_label(
                    Label::new(note_span)
                        .with_message(&note.message)
                        .with_color(c),
                );
            } else {
                builder = builder.with_note(&note.message);
            }
        }

        // Context lines (e.g. "In function 'main()':") become notes.
        for ctx in &group.contexts {
            builder = builder.with_note(ctx);
        }

        // Warning flag (e.g. "-Wunused-variable") becomes a help hint.
        if let Some(ref flag) = group.primary.flag {
            builder = builder.with_help(format!("warning flag: {flag}"));
        }

        builder.finish().eprint(&mut cache)?;
    }

    Ok(())
}

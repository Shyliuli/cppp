mod i18n;
mod parser;
mod renderer;
mod rewrite;
mod runner;
mod simplify;
mod types;

use std::io::{self, Write};
use std::process::ExitCode;

use types::Lang;

/// Prefix used to identify cppp-specific arguments.
const CPPP_PREFIX: &str = "--cppp-";

fn parse_lang(args: &[String]) -> Lang {
    // Check CLI args first: --cppp-lang=zh or --cppp-lang=en
    for arg in args {
        if let Some(val) = arg.strip_prefix("--cppp-lang=") {
            return match val {
                "zh" => Lang::Zh,
                _ => Lang::En,
            };
        }
    }
    // Fall back to CPPP_LANG env var.
    match std::env::var("CPPP_LANG").as_deref() {
        Ok("zh") => Lang::Zh,
        _ => Lang::En,
    }
}

fn has_raw_flag(args: &[String]) -> bool {
    args.iter().any(|a| a == "--cppp-raw")
}

/// Separate cppp-specific args from g++ args.
fn split_args(args: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut cppp_args = Vec::new();
    let mut gpp_args = Vec::new();
    for arg in args {
        if arg.starts_with(CPPP_PREFIX) {
            cppp_args.push(arg);
        } else {
            gpp_args.push(arg);
        }
    }
    (cppp_args, gpp_args)
}

fn main() -> ExitCode {
    let all_args: Vec<String> = std::env::args().skip(1).collect();
    let (cppp_args, gpp_args) = split_args(all_args);

    let raw_mode = has_raw_flag(&cppp_args);
    let lang = parse_lang(&cppp_args);

    // Run g++.
    let result = runner::run_gpp(&gpp_args);

    // Forward stdout unchanged.
    let _ = io::stdout().write_all(&result.stdout);

    let exit_code = result.exit_code as u8;

    // If raw mode or stderr is empty, pass through and exit.
    if raw_mode || result.stderr.is_empty() {
        let _ = io::stderr().write_all(&result.stderr);
        return ExitCode::from(exit_code);
    }

    let stderr_text = String::from_utf8_lossy(&result.stderr);

    // Parse diagnostics.
    let parsed = parser::parse_gcc_output(&stderr_text);

    // Print unparsed lines raw to stderr.
    for line in &parsed.unparsed_lines {
        eprintln!("{line}");
    }

    // If no groups were parsed, fall back to raw stderr.
    if parsed.groups.is_empty() {
        let _ = io::stderr().write_all(&result.stderr);
        return ExitCode::from(exit_code);
    }

    // Simplify verbose template types.
    let simplifier = simplify::TypeSimplifier::new();
    let mut groups = simplifier.simplify_groups(parsed.groups);

    // Rewrite messages into bilingual form.
    rewrite::rewrite_groups(&mut groups, lang);

    // Load source files for rendering.
    let file_contents = renderer::load_referenced_files(&groups);

    // Render diagnostics; on failure, fall back to raw stderr.
    if renderer::render_diagnostics(&groups, &file_contents).is_err() {
        let _ = io::stderr().write_all(&result.stderr);
    }

    ExitCode::from(exit_code)
}

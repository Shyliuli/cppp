use std::process::{Command, Stdio};

pub struct GppResult {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit_code: i32,
}

/// Run g++ with the user's arguments plus injected flags that ensure
/// machine-friendly, byte-indexed, uncolored diagnostics.
pub fn run_gpp(args: &[String]) -> GppResult {
    let injected = [
        "-fno-diagnostics-color",
        "-fdiagnostics-column-unit=byte",
        "-fdiagnostics-column-origin=1",
    ];

    let result = Command::new("g++")
        .args(args)
        .args(injected)
        .env("LC_ALL", "C") // Force English diagnostics for reliable parsing
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();

    match result {
        Ok(output) => GppResult {
            stdout: output.stdout,
            stderr: output.stderr,
            exit_code: output.status.code().unwrap_or(1),
        },
        Err(e) => {
            eprintln!("cppp: failed to run g++: {e}");
            GppResult {
                stdout: Vec::new(),
                stderr: Vec::new(),
                exit_code: 127,
            }
        }
    }
}

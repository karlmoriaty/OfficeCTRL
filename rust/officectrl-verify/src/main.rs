//! officectrl-verify — check a downloaded release against its SHA256SUMS and
//! assert a binary's `--version`.
//!
//! step one of the Rust plan: an isolated tool that exercises the Rust
//! toolchain, tests, and CI build path without touching the CLI or SDKs.
//!
//! usage:
//!   officectrl-verify checksums <dir>
//!   officectrl-verify version <exe> --expect X.Y.Z

mod sha256;

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::process::{Command, ExitCode};

fn usage() -> ExitCode {
    eprintln!("usage:");
    eprintln!("  officectrl-verify checksums <dir>");
    eprintln!("  officectrl-verify version <exe> --expect X.Y.Z");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("checksums") => match args.get(1) {
            Some(dir) => check_checksums(Path::new(dir)),
            None => usage(),
        },
        Some("version") => {
            let Some(exe) = args.get(1) else {
                return usage();
            };
            match args.iter().position(|a| a == "--expect") {
                Some(i) => match args.get(i + 1) {
                    Some(expect) => check_version(Path::new(exe), expect),
                    None => usage(),
                },
                None => usage(),
            }
        }
        _ => usage(),
    }
}

/// Parse one `sha256sum` line: "<64 hex><space><space or *><name>".
fn parse_sums_line(line: &str) -> Option<(&str, &str)> {
    let (hash, rest) = line.split_once(' ')?;
    let name = rest.trim_start_matches(' ').trim_start_matches('*');
    if hash.len() != 64
        || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        || name.is_empty()
    {
        return None;
    }
    Some((hash, name))
}

/// Last whitespace-separated word of a `--version` banner ("officectrl 1.2.4"
/// and a bare "1.2.4" both yield "1.2.4").
fn version_token(reported: &str) -> &str {
    reported.trim().split_whitespace().last().unwrap_or("")
}

fn file_sha256(path: &Path) -> std::io::Result<String> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut hasher = sha256::Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(sha256::hex(&hasher.finish()))
}

fn check_checksums(dir: &Path) -> ExitCode {
    let sums_path = dir.join("SHA256SUMS");
    let text = match std::fs::read_to_string(&sums_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", sums_path.display());
            return ExitCode::FAILURE;
        }
    };

    let mut ok = 0usize;
    let mut failures = 0usize;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((expected, name)) = parse_sums_line(line) else {
            eprintln!("fail  malformed line: {line}");
            failures += 1;
            continue;
        };
        let path = dir.join(name);
        match file_sha256(&path) {
            Ok(actual) if actual.eq_ignore_ascii_case(expected) => {
                println!("ok    {name}");
                ok += 1;
            }
            Ok(actual) => {
                eprintln!("fail  {name}: expected {expected}, got {actual}");
                failures += 1;
            }
            Err(e) => {
                eprintln!("fail  {name}: {e}");
                failures += 1;
            }
        }
    }

    println!("\n{ok} verified, {failures} failed");
    if failures == 0 && ok > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn check_version(exe: &Path, expect: &str) -> ExitCode {
    let output = match Command::new(exe).arg("--version").output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: cannot run {}: {e}", exe.display());
            return ExitCode::FAILURE;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reported = stdout.trim();
    if output.status.success() && version_token(reported) == expect {
        println!("ok    {} --version -> {reported}", exe.display());
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "fail  {} --version -> status {:?}, stdout {reported:?}, stderr {:?} (expected {expect})",
            exe.display(),
            output.status.code(),
            stderr.trim()
        );
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn parses_sha256sum_lines() {
        let text = format!("{H}  officectrl-win-x64.exe");
        assert_eq!(
            parse_sums_line(&text),
            Some((H, "officectrl-win-x64.exe"))
        );
        let star = format!("{H} *officectrl-linux-x64");
        assert_eq!(parse_sums_line(&star), Some((H, "officectrl-linux-x64")));
    }

    #[test]
    fn rejects_malformed_sums_lines() {
        assert_eq!(parse_sums_line("abc123  file"), None);
        assert_eq!(parse_sums_line("nonsense"), None);
        assert_eq!(parse_sums_line(&format!("{H}  ")), None);
    }

    #[test]
    fn version_token_takes_last_word() {
        assert_eq!(version_token("1.2.4\n"), "1.2.4");
        assert_eq!(version_token("officectrl 1.2.4"), "1.2.4");
        assert_eq!(version_token(""), "");
    }
}

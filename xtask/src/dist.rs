//! Builds `gitter` for other systems, and zips the programs like the downloads of a release.

use crate::{Result, cannot, cargo, output, root, run_shown};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use std::process::Command;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

pub const MAC: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];
pub const LINUX: [&str; 2] = ["aarch64-unknown-linux-musl", "x86_64-unknown-linux-musl"];
pub const WINDOWS: [&str; 2] = ["aarch64-pc-windows-gnullvm", "x86_64-pc-windows-gnu"];

const SUMS: &str = "SHA256SUMS";

pub fn build_all() -> Result {
    let mut targets = Vec::new();
    if cfg!(target_os = "macos") {
        targets.extend(MAC);
    } else {
        eprintln!("warning: skipping the Mac builds, which need a Mac");
    }
    targets.extend(LINUX);
    targets.extend(WINDOWS);
    build(&targets)
}

/// Builds `targets`, and leaves only their zips in `artifacts/release`.
pub fn build(targets: &[&str]) -> Result {
    check_tools(targets)?;

    let release = root().join("artifacts/release");
    remove_old(&release)?;
    fs::create_dir_all(&release).map_err(|e| cannot("create", &release, e))?;

    let mut sums = String::new();
    for target in targets {
        let name = format!("gitter-{target}.zip");
        let zip = zip_program(&build_target(target)?)?;
        let path = release.join(&name);
        fs::write(&path, &zip).map_err(|e| cannot("write", &path, e))?;
        sums.push_str(&format!("{}  {name}\n", sha256(&zip)));
    }
    // Last, so that there are no checksums if a build is missing.
    let path = release.join(SUMS);
    fs::write(&path, &sums).map_err(|e| cannot("write", &path, e))?;

    println!("\nIn {}:\n{}", release.display(), sums.trim_end());
    Ok(())
}

/// Finds what is missing before the first build, not after an hour of them.
fn check_tools(targets: &[&str]) -> Result {
    if targets.iter().any(|target| MAC.contains(target)) {
        if !cfg!(target_os = "macos") {
            return Err("the Mac builds need a Mac".into());
        }
        // Without rustup, cargo says itself what it lacks.
        if let Some(installed) = output("rustup", &["target", "list", "--installed"]) {
            let missing: Vec<_> = MAC
                .into_iter()
                .filter(|target| !installed.lines().any(|line| line == *target))
                .collect();
            if !missing.is_empty() {
                let missing = missing.join(" ");
                return Err(format!(
                    "Rust cannot build for {missing} yet\n  tip: run `rustup target add {missing}`"
                ));
            }
        }
    }
    if targets.iter().any(|target| !MAC.contains(target)) {
        if output("cross", &["--version"]).is_none() {
            return Err("cross is not installed\n  tip: run `cargo install cross --git \
                        https://github.com/cross-rs/cross`"
                .into());
        }
        // `cross` can also use another engine, such as podman.
        let engine = std::env::var("CROSS_CONTAINER_ENGINE").unwrap_or_else(|_| "docker".into());
        if output(&engine, &["ps"]).is_none() {
            return Err(format!("{engine} is not running, and cross needs it"));
        }
    }
    Ok(())
}

/// Builds one target, and returns its program.
fn build_target(target: &str) -> Result<Program> {
    let args = ["build", "--release", "--package", "gitter-rs", "--target", target];
    // The builds must end up where they are looked for below, whatever the settings say.
    let target_dir = root().join("target");
    if MAC.contains(&target) {
        cargo(&args, &["--target-dir".into(), target_dir.display().to_string()])?;
    } else {
        run_shown("cross", Command::new("cross").args(args).env("CARGO_TARGET_DIR", &target_dir))?;
    }
    let name = if target.contains("windows") { "gitter.exe" } else { "gitter" };
    let path = target_dir.join(target).join("release").join(name);
    let bytes = fs::read(&path).map_err(|e| cannot("read", &path, e))?;
    Ok(Program { name, bytes })
}

struct Program {
    name: &'static str,
    bytes: Vec<u8>,
}

fn zip_program(program: &Program) -> Result<Vec<u8>> {
    let options = SimpleFileOptions::default().compression_level(Some(9)).unix_permissions(0o755);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(program.name, options).map_err(|e| e.to_string())?;
    zip.write_all(&program.bytes).map_err(|e| e.to_string())?;
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Deletes what an earlier build left, and nothing else that may be there.
fn remove_old(release: &Path) -> Result {
    let Ok(entries) = fs::read_dir(release) else {
        return Ok(());
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name == SUMS || (name.starts_with("gitter-") && name.ends_with(".zip")) {
            fs::remove_file(&path).map_err(|e| cannot("delete", &path, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn zips_a_program_that_can_be_run() {
        let program = Program {
            name: "gitter",
            bytes: b"code".to_vec(),
        };
        let zip = zip_program(&program).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
        assert_eq!(archive.len(), 1);
        let mut file = archive.by_name("gitter").unwrap();
        assert_eq!(file.unix_mode().unwrap() & 0o777, 0o755);
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        assert_eq!(content, "code");
    }

    #[test]
    fn writes_checksums_in_hex() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(sha256(b""), empty);
    }
}

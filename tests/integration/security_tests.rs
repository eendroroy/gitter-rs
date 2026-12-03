use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn workspace(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gitter-sec-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("ws")).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .envs(crate::GIT_TEST_ENV)
        .args(["-c", "commit.gpgsign=false", "-C"])
        .arg(dir)
        .args(args)
        .output()
        .unwrap()
        .status;
    assert!(status.success(), "git {:?}", args);
}

fn gitter(dir: &Path, args: &[&str]) -> Output {
    Command::cargo_bin("gitter")
        .unwrap()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap()
}

const SUMMARY: &str = "it's $(touch PWNED) `touch PWNED`; touch PWNED \"q\"  end";

fn hostile_repo(root: &Path) -> PathBuf {
    let repo = root.join("ws/repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", SUMMARY]);
    repo
}

#[test]
fn bash_placeholders_are_never_evaluated() {
    let root = workspace("bash");
    let repo = hostile_repo(&root);
    for code in [
        "echo {_commit:s_}",
        "echo \"{_commit:s_}\"",
        "echo '{_commit:s_}'",
        "echo \"$(echo \"{_commit:s_}\")\"",
        "# it's a comment\necho {_commit:s_}",
        "cat <<END\n{_commit:s_}\nEND",
    ] {
        let o = gitter(&root.join("ws"), &["-i", "never", "-c", "never", "bash", "--", code]);
        let stdout = String::from_utf8_lossy(&o.stdout);
        assert!(stdout.contains("$(touch PWNED)"), "{code}: {stdout}");
        assert!(!repo.join("PWNED").exists(), "{code} executed repository content");
    }
    let o =
        gitter(&root.join("ws"), &["-i", "never", "-c", "never", "bash", "echo \"{_commit:s_}\""]);
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), SUMMARY);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn processed_scripts_never_evaluate_placeholders() {
    let root = workspace("script");
    let repo = hostile_repo(&root);
    let script = root.join("s.sh");
    fs::write(&script, "echo \"{_commit:s_}\"\n").unwrap();
    let path = script.to_str().unwrap();
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let bin = if shell == "powershell" { "pwsh" } else { shell };
        if Command::new(bin).arg("--version").output().is_err() {
            continue;
        }
        let o = gitter(
            &root.join("ws"),
            &["-i", "never", "-c", "never", "script", "-P", "-S", shell, path],
        );
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), SUMMARY, "{shell}");
        assert!(!repo.join("PWNED").exists(), "{shell} executed repository content");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_sync_rejects_unsafe_entries() {
    let root = workspace("meta");
    let ws = root.join("ws");
    for entry in [
        "path = \"../escaped\"\nurl = \"u\"",
        "path = \"a/../../escaped\"\nurl = \"u\"",
        "path = \"\"\nurl = \"u\"",
        "path = \"a\"\nurl = \"--upload-pack=touch PWNED\"",
        "path = \"a\"\nurl = \"u\"\nbranch = \"--force\"",
    ] {
        fs::write(ws.join(".gitter.meta.toml"), format!("version = 1\n[[repos]]\n{entry}\n"))
            .unwrap();
        let o = gitter(&ws, &["meta", "sync"]);
        assert!(!o.status.success(), "{entry} was accepted");
        assert!(String::from_utf8_lossy(&o.stderr).contains("Invalid metafile"), "{entry}");
    }
    assert!(!root.join("escaped").exists());
    fs::remove_dir_all(root).unwrap();
}

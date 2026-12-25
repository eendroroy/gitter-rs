//! Placeholders in shell code: the value must arrive intact wherever the placeholder is written.

use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Two spaces, so that an unquoted expansion shows.
const NAME: &str = "re  po";
const SUMMARY: &str = "it's $(touch PWNED) `touch PWNED`; touch PWNED \"q\"  end";

/// A repository called `NAME` with two commits, the last one with the message `SUMMARY`.
fn workspace(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-shell-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("ws").join(NAME);
    fs::create_dir_all(&repo).unwrap();
    for args in [
        &["init", "-q"][..],
        &["commit", "-q", "--allow-empty", "-m", "one"],
        &["commit", "-q", "--allow-empty", "-m", SUMMARY],
    ] {
        let status = Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", "user.name=Ada", "-c", "user.email=a@x"])
            .arg("-C")
            .arg(&repo)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    root
}

fn gitter(root: &Path, args: &[&str]) -> Output {
    Command::cargo_bin("gitter")
        .unwrap()
        .arg("-C")
        .arg(root.join("ws"))
        .args(["-i", "never", "-c", "never"])
        .args(args)
        .output()
        .unwrap()
}

/// Runs each script on its own and compares its output, with `NAME` and `SUMMARY` filled in.
fn check(shell: &str, cases: &[(&str, &str)]) {
    if !crate::installed(if shell == "powershell" { "pwsh" } else { shell }) {
        return;
    }
    let root = workspace(shell);
    let script = root.join("script");
    for (code, expected) in cases {
        fs::write(&script, code).unwrap();
        let o = gitter(&root, &["script", "-P", "-S", shell, script.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
        let expected = expected.replace("NAME", NAME).replace("SUMMARY", SUMMARY);
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert_eq!(stdout.trim_end_matches('\n'), expected, "{shell}: {code}\n{stderr}");
        assert!(!root.join("ws").join(NAME).join("PWNED").exists(), "{shell} executed: {code}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Syntax that bash and zsh share.
const POSIX: &[(&str, &str)] = &[
    // Heredocs, with a plain and a quoted delimiter.
    ("cat <<END\n\"{_name_}\" {_commit:c_}\nEND\necho x", "\"NAME\" 2\nx"),
    ("cat <<END\ndon't\nEND\necho {_name_}", "don't\nNAME"),
    ("cat <<END\n$(echo '{_name_}') \"\nEND\necho {_name_}", "NAME \"\nNAME"),
    (
        "cat <<'END'\n$HOME `x` \\n {_commit:s_}\nEND\necho {_name_}",
        "$HOME `x` \\n SUMMARY\nNAME",
    ),
    ("cat <<-'E F'\n\tit's {_name_}\n\tE F\necho {_name_}", "it's NAME\nNAME"),
    ("cat <<\\END\n$HOME\nEND\necho '{_name_}'", "$HOME\nNAME"),
    (
        "cat /dev/fd/3 - 3<<'LONG ONE' <<'B'\n{_name_} a\nLONG ONE\n{_name_} b\nB\necho {_name_}",
        "NAME a\nNAME b\nNAME",
    ),
    ("cat <<<'{_name_}' && echo $((1 << 2)) '{_name_}'", "NAME\n4 NAME"),
    // Quotes start afresh inside a substitution.
    ("echo \"$(echo '{_name_}')\"", "NAME"),
    ("echo \"$(echo \"{_commit:s_}\")\"", "SUMMARY"),
    ("echo \"`echo '{_name_}'` it's {_name_}\"", "NAME it's NAME"),
    ("echo \"${NONE:-\"{_name_}\"} it's {_name_}\"", "NAME it's NAME"),
    ("echo ${NONE:-'{_name_}'} \"${NONE:-'{_name_}'}\"", "NAME 'NAME'"),
    (
        "x='{_name_}/x'; echo \"${x#'{_name_}'}\" \"${x#{_name_}}\" \"${x%'/'*} {_name_}\"",
        "/x /x NAME NAME",
    ),
    (
        "case ${NONE:-'{_name_}'} in '{_name_}') echo same '{_name_}{_name_}';; esac",
        "same NAMENAME",
    ),
    // Comments.
    ("echo a;# don't\necho {_name_}", "a\nNAME"),
    ("(# don't\necho {_name_})", "NAME"),
    ("x='# '; echo \"${x/ #/}\" a#b'{_name_}'", "#  a#bNAME"),
    // Escapes.
    ("echo $'it\\'s {_name_}' {_name_}", "it's NAME NAME"),
    ("echo $'a\\\\' '{_name_}'", "a\\ NAME"),
    ("echo \\{_name_}", "NAME"),
    ("printf '%s\\n' \"x\\{_name_}\" 'x\\{_name_}'", "x\\NAME\nx\\NAME"),
    ("echo \"${_commit:c_}\" ${_name_}", "$2 $NAME"),
    // Numbers stay numbers.
    ("echo $(( {_commit:c_} + 1 )) {1..{_commit:c_}}", "3 1 2"),
    ("((x = {_commit:c_} * 2)); echo $x{_commit:c_} n{_commit:c_}", "42 n2"),
    ("echo {_commit:c_}>&1", "2"),
];

/// Syntax that bash 3.2, which comes with macOS, cannot read.
const POSIX_MODERN: &[(&str, &str)] = &[
    ("echo \"$(case x in x) echo '{_name_}';; esac) '{_name_}'\"", "NAME 'NAME'"),
    ("echo \"$(# don't )\necho '{_name_}')\"", "NAME"),
];

#[test]
fn bash_keeps_values_intact_in_every_context() {
    check("bash", POSIX);
    let modern = Command::new("bash").args(["-c", "((BASH_VERSINFO[0] >= 4))"]).status();
    if modern.is_ok_and(|status| status.success()) {
        check("bash", POSIX_MODERN);
    }
}

#[test]
fn zsh_keeps_values_intact_in_every_context() {
    check("zsh", POSIX);
    check("zsh", POSIX_MODERN);
}

#[test]
fn bash_command_uses_the_same_rendering() {
    let root = workspace("command");
    let o = gitter(&root, &["bash", "echo \"$(echo '{_commit:s_}')\";# don't\necho {_name_}"]);
    assert_eq!(String::from_utf8_lossy(&o.stdout), format!("{SUMMARY}\n{NAME}\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fish_keeps_values_intact_in_every_context() {
    check(
        "fish",
        &[
            ("echo \"{_name_}_suffix\" '{_name_}_x' {_name_}_y", "NAME_suffix NAME_x NAME_y"),
            ("echo \"{_name_}[1]\"", "NAME[1]"),
            ("echo 'it\\'s {_name_}' {_name_}", "it's NAME NAME"),
            ("echo \"$(echo '{_commit:s_}')\"", "SUMMARY"),
            ("echo a;# don't\necho {_name_}", "a\nNAME"),
            ("echo \\{_name_} \"\\{_name_}\" '\\{_name_}'", "NAME \\NAME \\NAME"),
            ("echo \"${_name_}\" ${_name_}", "$NAME $NAME"),
            ("math {_commit:c_} + 1", "3"),
        ],
    );
}

#[test]
fn elvish_keeps_values_intact_in_every_context() {
    check(
        "elvish",
        &[
            ("echo {_name_}-suffix x{_name_}_y {_name_}/z", "NAME-suffix xNAME_y NAME/z"),
            ("echo \"a {_name_}_b\" 'it''s {_name_}_c'", "a NAME_b it's NAME_c"),
            ("echo \"\\\"{_commit:s_}\\{_name_}\"", "\"SUMMARY\\NAME"),
            ("echo a;# don't\necho {_name_}", "a\nNAME"),
            ("echo (+ {_commit:c_} 1) {_name_}{_name_}", "3 NAMENAME"),
            ("echo ${_name_} \"${_name_}\"", "$NAME $NAME"),
        ],
    );
}

/// PowerShell starts slowly, so its cases share two scripts.
#[test]
fn powershell_keeps_values_intact_in_every_context() {
    check(
        "powershell",
        &[
            (
                r#"<# Don't edit #>
Write-Output {_commit:s_}
Write-Output 'it''s $x `n "{_commit:s_}"'
Write-Output "it's ""{_name_}"" $('{_name_}')"
Write-Output ‘it’’s {_name_}’ “it's {_name_}”
Write-Output "$('$x `n "{_name_}"')"
Write-Output a;# don't
Write-Output {_name_}
Write-Output @"
"don't" {_commit:s_} $('{_name_}')
"@
Write-Output @'
$x "don't" {_commit:s_}
'@
Write-Output @'
no ‘placeholder’ {here}
'@
Write-Output {_name_}"#,
                "SUMMARY
it's $x `n \"SUMMARY\"
it's \"NAME\" NAME
it’s NAME
it's NAME
$x `n \"NAME\"
a
NAME
\"don't\" SUMMARY NAME
$x \"don't\" SUMMARY
no ‘placeholder’ {here}
NAME",
            ),
            (
                r#"function Show { $args -join '|' }
Show {_name_}.txt a/{_name_}.d/b {_name_}{_name_}
Show {_name_}-x.{_commit:c_} n{_commit:c_}
Show -DX={_name_} --x={_name_}.b
Show `{_name_} "`{_name_}" ${_name_} "${_name_}"
Show ({_commit:c_} + 1) ({_commit:c_} -lt 10) @(1..{_commit:c_}).Count
Show ('{_name_}'.Length) ({_name_} -eq '{_name_}')
& "./{_name_}.ps1""#,
                "NAME.txt|a/NAME.d/b|NAMENAME
NAME-x.2|n2
-DX=NAME|--x=NAME.b
NAME|NAME|$NAME|$NAME
3|True|2
6|True",
            ),
        ],
    );
}

//! Finds the code among the arguments of a shell, as in `gitter exec sh -c 'echo {_name_}'`.

use clap_complete::Shell;
use std::ops::Range;
use std::path::Path;

/// Options of bash that are whole words, which it also takes after a single `-`.
const BASH_WORDS: [&str; 16] = [
    "debug",
    "debugger",
    "dump-po-strings",
    "dump-strings",
    "help",
    "init-file",
    "login",
    "noediting",
    "noprofile",
    "norc",
    "posix",
    "pretty-print",
    "rcfile",
    "restricted",
    "verbose",
    "version",
];

/// Options that are whole words and take the next argument as their value.
const WORDS_WITH_VALUE: [&str; 6] = ["rcfile", "init-file", "emulate", "rc", "db", "sock"];

/// When `bin` is a shell: which one, and the positions of the arguments that it runs as code.
pub fn shell_code(bin: &str, args: &[String]) -> Option<(Shell, Vec<usize>)> {
    let name = Path::new(bin).file_name()?.to_string_lossy().to_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    let (shell, code) = match name {
        "sh" | "bash" | "dash" | "ash" | "ksh" | "mksh" | "csh" | "tcsh" => {
            (Shell::Bash, operand(name, args).into_iter().collect())
        }
        "zsh" => (Shell::Zsh, operand(name, args).into_iter().collect()),
        "elvish" => (Shell::Elvish, operand(name, args).into_iter().collect()),
        "fish" => (Shell::Fish, fish(args)),
        "pwsh" | "powershell" => (Shell::PowerShell, powershell(name, args).collect()),
        _ => return None,
    };
    Some((shell, code))
}

/// For shells where `-c` is a switch that makes the first operand, after all options, the code.
fn operand(shell: &str, args: &[String]) -> Option<usize> {
    let mut has_code = false;
    let mut index = 0;
    while let Some(arg) = args.get(index) {
        let Some(flags) = arg.strip_prefix(['-', '+']) else { break };
        index += 1;
        if matches!(flags, "" | "-") {
            break;
        }
        let word = flags.trim_start_matches('-');
        if flags.starts_with('-') || shell == "elvish" || BASH_WORDS.contains(&word) {
            has_code |= word == "c";
            index += usize::from(WORDS_WITH_VALUE.contains(&word));
            continue;
        }
        // `-o` takes the name of a setting: in ksh and zsh the rest of the word, if there is any,
        // and in the others always the next argument.
        let (flags, values) = match flags.split_once('o') {
            Some((flags, name)) if matches!(shell, "ksh" | "mksh" | "zsh") => {
                (flags, usize::from(name.is_empty()))
            }
            _ => (flags, flags.matches(['o', 'O']).count()),
        };
        has_code |= flags.contains('c');
        index += values;
    }
    (has_code && index < args.len()).then_some(index)
}

/// fish runs the values of `-c` and `-C`, which can be part of the same argument.
fn fish(args: &[String]) -> Vec<usize> {
    let mut code = Vec::new();
    let mut index = 0;
    while let Some(option) = args.get(index).and_then(|arg| arg.strip_prefix('-')) {
        let (is_code, takes_next) = if let Some(word) = option.strip_prefix('-') {
            let (name, value) = word.split_once('=').map_or((word, None), |(n, v)| (n, Some(v)));
            if name.is_empty() {
                break;
            }
            let is = |options: &[&str]| options.iter().any(|option| option.starts_with(name));
            let is_code = is(&["command", "init-command"]);
            let has_value = is_code || is(&["debug-output", "features", "profile-startup"]);
            (is_code, has_value && value.is_none())
        } else {
            match option.find(['c', 'C', 'd', 'D', 'f', 'o', 'p']) {
                Some(at) => (option[at..].starts_with(['c', 'C']), at + 1 == option.len()),
                None => (false, false),
            }
        };
        index += usize::from(takes_next);
        if is_code {
            code.push(index);
        }
        index += 1;
    }
    code
}

/// PowerShell runs everything after `-Command`, and Windows PowerShell also what has no option.
fn powershell(name: &str, args: &[String]) -> Range<usize> {
    for (index, arg) in args.iter().enumerate() {
        let arg = arg.to_lowercase();
        if name == "pwsh" && arg.ends_with(".ps1") {
            return 0..0;
        }
        let option = arg.trim_start_matches(['-', '/']);
        if option.is_empty() || option == arg {
            continue;
        }
        let code = index + 1;
        if "command".starts_with(option) {
            return code..args.len();
        }
        if option == "cwa" || "commandwithargs".starts_with(option) {
            return code..args.len().min(code + 1);
        }
        if "file".starts_with(option) || "encodedcommand".starts_with(option) {
            return 0..0;
        }
    }
    if name == "pwsh" { 0..0 } else { 0..args.len() }
}

#[cfg(test)]
mod tests {
    use super::shell_code;

    fn code(line: &str) -> Option<Vec<usize>> {
        let mut words = line.split(' ').map(str::to_string);
        let bin = words.next().unwrap();
        shell_code(&bin, &words.collect::<Vec<_>>()).map(|(_, code)| code)
    }

    #[test]
    fn finds_the_code_for_powershell() {
        assert_eq!(code("pwsh -NoProfile -Command a b"), Some(vec![2, 3]));
        assert_eq!(code("PowerShell.exe /c a b"), Some(vec![1, 2]));
        assert_eq!(code("pwsh -cwa a b"), Some(vec![1]));
        assert_eq!(code("pwsh -File x -c a"), Some(vec![]));
        assert_eq!(code("pwsh x.ps1 -c a"), Some(vec![]));
        assert_eq!(code("pwsh -c"), Some(vec![]));
        // Windows PowerShell takes a command by default.
        assert_eq!(code("powershell a b"), Some(vec![0, 1]));
    }

    #[test]
    fn only_shells_with_a_code_option_have_code() {
        assert_eq!(code("cargo -c a"), None);
        assert_eq!(code("bash x.sh -c a"), Some(vec![]));
        assert_eq!(code("bash -c"), Some(vec![]));
        assert_eq!(code("C:/bin/bash.exe -c a b"), Some(vec![1]));
        assert_eq!(code("fish -ca -C b x.fish -c c"), Some(vec![0, 2]));
    }
}

//! Placeholder rendering for shell code.
//!
//! Values come from repository content (commit messages, branch and author names), so text is
//! never pasted into the code. Each placeholder becomes a reference to an environment variable,
//! which shells expand without evaluating the result. Only plain numbers are pasted, because
//! arithmetic and ranges need them in the code and they cannot carry any.

mod elvish;
mod fish;
mod posix;
mod powershell;

use crate::placeholder::processor::{evaluate_placeholders, replace_placeholders};
use crate::repository::repositories::Properties;
use clap_complete::Shell;
use std::collections::HashMap;
use std::process::Command;

pub use powershell::quote as quote_powershell;

/// The environment variables that rendered code refers to.
pub struct ShellEnv(Vec<(String, String)>);

impl ShellEnv {
    pub fn export(self, command: &mut Command) {
        if cfg!(windows) && !self.0.is_empty() {
            let current = std::env::var("WSLENV").unwrap_or_default();
            command.env("WSLENV", wslenv(&current, &self.0));
        }
        command.envs(self.0);
    }
}

/// `bash` on Windows is usually WSL's, which only receives the variables listed in `WSLENV`.
fn wslenv(current: &str, env: &[(String, String)]) -> String {
    let mut list: Vec<String> = Vec::new();
    list.extend((!current.is_empty()).then(|| current.to_string()));
    list.extend(env.iter().map(|(name, _)| format!("{name}/u")));
    list.join(":")
}

/// Replaces every known placeholder in `code`, following the quoting around it.
pub fn render_shell(code: &str, shell: Shell, props: &Properties) -> (String, ShellEnv) {
    let (mut args, env) = render_shell_args(&[code.to_string()], &[0], shell, props);
    (args.remove(0), env)
}

/// Replaces every known placeholder in the arguments of a shell. Those at the positions `code` are
/// rendered as shell code; the others are data, which can hold the plain value.
pub fn render_shell_args(
    args: &[String],
    code: &[usize],
    shell: Shell,
    props: &Properties,
) -> (Vec<String>, ShellEnv) {
    // PowerShell joins its code arguments, so a string can go on from one to the next: scan them as
    // one text. No argument can contain the NUL that marks where to split it again.
    let (texts, parts) = match shell {
        Shell::PowerShell => {
            let all: Vec<&str> = code.iter().map(|&index| args[index].as_str()).collect();
            (vec![all.join("\0")], code.len())
        }
        _ => (code.iter().map(|&index| args[index].clone()).collect(), 1),
    };
    let mut cur = Cursor {
        code: "",
        pos: 0,
        end: 0,
        out: String::new(),
        values: evaluate_placeholders(&args.join(" "), props),
        names: HashMap::new(),
        env: Vec::new(),
    };
    let mut rendered: Vec<String> =
        args.iter().map(|arg| replace_placeholders(arg, &cur.values)).collect();
    let mut positions = code.iter();
    for text in &texts {
        (cur.code, cur.pos, cur.end) = (text, 0, text.len());
        match shell {
            Shell::PowerShell => powershell::render(&mut cur),
            Shell::Elvish => elvish::render(&mut cur),
            Shell::Fish => fish::render(&mut cur),
            _ => posix::render(&mut cur),
        }
        for (part, &index) in cur.out.splitn(parts, '\0').zip(positions.by_ref()) {
            rendered[index] = part.to_string();
        }
        cur.out.clear();
    }
    (rendered, ShellEnv(cur.env))
}

/// Walks shell code, copying it to `out` with the placeholders replaced.
struct Cursor<'a> {
    code: &'a str,
    pos: usize,
    end: usize,
    out: String,
    /// Value of every known placeholder in the code, by its full tag.
    values: HashMap<String, String>,
    names: HashMap<&'a str, String>,
    env: Vec<(String, String)>,
}

impl<'a> Cursor<'a> {
    fn rest(&self) -> &'a str {
        &self.code[self.pos..self.end]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn copy(&mut self, len: usize) {
        self.replace(len, &self.rest()[..len]);
    }

    fn copy_chars(&mut self, count: usize) {
        self.copy(self.rest().chars().take(count).map(char::len_utf8).sum());
    }

    /// Skips `len` bytes of code and writes `text` instead.
    fn replace(&mut self, len: usize, text: &str) {
        self.pos += len;
        self.out.push_str(text);
    }

    /// Runs `work` on only the next `len` bytes of code.
    fn within(&mut self, len: usize, work: impl FnOnce(&mut Self)) {
        let end = std::mem::replace(&mut self.end, self.pos + len);
        work(self);
        self.end = end;
    }

    /// The known placeholder that starts here.
    fn tag(&self) -> Option<&'a str> {
        self.tag_in(self.rest())
    }

    /// Whether a known placeholder starts right after `c`, the current character.
    fn tag_follows(&self, c: char) -> bool {
        self.tag_in(&self.rest()[c.len_utf8()..]).is_some()
    }

    fn tag_in(&self, text: &'a str) -> Option<&'a str> {
        self.values
            .keys()
            .find(|tag| text.starts_with(tag.as_str()))
            .map(|tag| &text[..tag.len()])
    }

    fn has_tag(&self, text: &str) -> bool {
        self.values.keys().any(|tag| text.contains(tag.as_str()))
    }

    /// Name of the environment variable that holds the value of `tag`.
    fn variable(&mut self, tag: &'a str) -> String {
        if let Some(name) = self.names.get(tag) {
            return name.clone();
        }
        let name = format!("GITTER_PH_{}", self.env.len());
        self.env.push((name.clone(), self.values[tag].clone()));
        self.names.insert(tag, name.clone());
        name
    }

    /// The value of `tag`, the placeholder here, when it can be pasted as a number: it has no
    /// leading zero to lose and does not join a name, a number or a redirection next to it.
    fn number(&self, tag: &str) -> Option<String> {
        let value = self.values[tag].as_str();
        let plain = value == "0"
            || (matches!(value.len(), 1..=18)
                && !value.starts_with('0')
                && value.bytes().all(|b| b.is_ascii_digit()));
        let joins = |c: char| c.is_alphanumeric() || "_$<>".contains(c);
        let before = self.out.chars().next_back();
        let after = self.rest()[tag.len()..].chars().next();
        (plain && !before.is_some_and(joins) && !after.is_some_and(|c| joins(c) || c == '{'))
            .then(|| value.to_string())
    }

    /// Whether a `#` here would start a comment: after a space or one of `separators`.
    fn at_token_start(&self, separators: &str) -> bool {
        let before = self.code[..self.pos].chars().next_back();
        before.is_none_or(|c| c.is_whitespace() || separators.contains(c))
    }

    /// Whether the code continues with exactly the word `word`.
    fn at_word(&self, word: &str) -> bool {
        self.rest().strip_prefix(word).is_some_and(|after| {
            !after.starts_with(|c: char| c.is_alphanumeric() || "_-=./".contains(c))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::wslenv;

    #[test]
    fn wslenv_lists_the_variables_after_the_current_ones() {
        let env = [("GITTER_PH_0", "a"), ("GITTER_PH_1", "b")]
            .map(|(name, value)| (name.to_string(), value.to_string()));
        assert_eq!(wslenv("", &env), "GITTER_PH_0/u:GITTER_PH_1/u");
        assert_eq!(wslenv("GOPATH/p", &env[..1]), "GOPATH/p:GITTER_PH_0/u");
    }
}

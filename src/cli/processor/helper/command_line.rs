use colored::Colorize;
use std::borrow::Cow;
use std::ffi::OsString;

/// The command as it is shown: colored, and quoted so that a shell would read the same arguments.
pub fn command_line<S: AsRef<str>>(bin: &str, args: &[S]) -> String {
    let mut line = quote(bin).green().to_string();
    if !args.is_empty() {
        let args: Vec<_> = args.iter().map(|arg| quote(arg.as_ref())).collect();
        line.push(' ');
        line.push_str(&args.join(" ").yellow().to_string());
    }
    line
}

/// A command line of gitter itself, as `gitter run -v` shows it. A configuration file can come from
/// someone else, and must not hide a part of the command with control characters.
pub fn gitter_line(args: &[OsString]) -> String {
    let shown = |arg: &OsString| {
        let arg = arg.to_string_lossy();
        // `--filter='a b'` is easier to read than `'--filter=a b'`.
        let line = match arg.split_once('=') {
            Some((option, value)) if option.starts_with("--") && quote(option) == option => {
                format!("{option}={}", quote(value))
            }
            _ => quote(&arg).into_owned(),
        };
        let is_hidden = |c: char| c.is_control() && c != '\n' && c != '\t';
        line.chars().fold(String::new(), |line, c| match is_hidden(c) {
            true => line + &c.escape_default().to_string(),
            false => line + &c.to_string(),
        })
    };
    let words: Vec<String> = args.iter().skip(1).map(shown).collect();
    format!("{} {}", "gitter".green(), words.join(" ").yellow())
}

/// Quotes `text` for POSIX shells, but only if it needs that.
fn quote(text: &str) -> Cow<'_, str> {
    let plain = |c: char| c.is_alphanumeric() || "_-./:=@%+,~^".contains(c);
    // At the start of a word, some shells replace what follows these.
    if !text.is_empty() && !text.starts_with(['~', '^', '=']) && text.chars().all(plain) {
        text.into()
    } else if text.contains('\'') && !text.contains(['"', '$', '`', '\\', '!']) {
        format!("\"{text}\"").into()
    } else {
        format!("'{}'", text.replace('\'', r"'\''")).into()
    }
}

#[cfg(test)]
mod tests {
    use super::quote;

    #[test]
    fn quotes_only_what_a_shell_would_change() {
        for plain in ["--format=%h", "HEAD~1", "HEAD^", "a/b.c", "user@host:x", "Zoë", "-n1,2"] {
            assert_eq!(quote(plain), plain);
        }
        for (text, quoted) in [
            ("", "''"),
            ("two words", "'two words'"),
            ("*.rs", "'*.rs'"),
            ("$HOME", "'$HOME'"),
            ("~", "'~'"),
            ("#1", "'#1'"),
            ("a\nb", "'a\nb'"),
            ("it's", "\"it's\""),
            ("it's $5", r"'it'\''s $5'"),
        ] {
            assert_eq!(quote(text), quoted);
        }
    }
}

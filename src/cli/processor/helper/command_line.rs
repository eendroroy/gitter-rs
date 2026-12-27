use colored::Colorize;
use std::borrow::Cow;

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

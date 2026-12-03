//! Placeholder rendering for shell code.
//!
//! Values come from repository content (commit messages, branch and author names), so they are
//! never pasted into the code. Each placeholder becomes a reference to an environment variable,
//! which shells expand without evaluating the result.

use crate::placeholder::processor::evaluate_placeholders;
use crate::repository::repositories::Properties;
use clap_complete::Shell;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum Quote {
    None,
    Single,
    Double,
}

pub struct ShellRender {
    pub code: String,
    pub env: Vec<(String, String)>,
}

fn reference(shell: Shell, quote: Quote, name: &str, value: &str) -> String {
    match (shell, quote) {
        (Shell::PowerShell, Quote::Single) => {
            // A variable cannot be spliced into a literal string, so escape the value instead.
            value.chars().fold(String::new(), |mut out, c| {
                if matches!(c, '\'' | '\u{2018}'..='\u{201B}') {
                    out.push(c);
                }
                out.push(c);
                out
            })
        }
        (Shell::PowerShell, _) => format!("${{env:{name}}}"),
        (Shell::Elvish, Quote::None) => format!("$E:{name}"),
        (Shell::Elvish, Quote::Single) => format!("'$E:{name}'"),
        (Shell::Elvish, Quote::Double) => format!("\"$E:{name}\""),
        (Shell::Fish, Quote::None) => format!("\"${name}\""),
        (Shell::Fish, Quote::Single) => format!("'\"${name}\"'"),
        (Shell::Fish, Quote::Double) => format!("${name}"),
        (_, Quote::None) => format!("\"${{{name}}}\""),
        (_, Quote::Single) => format!("'\"${{{name}}}\"'"),
        (_, Quote::Double) => format!("${{{name}}}"),
    }
}

/// Replaces every known placeholder in `code`, following the quoting around it.
pub fn render_shell(code: &str, shell: Shell, props: &Properties) -> ShellRender {
    let values = evaluate_placeholders(code, props);
    let mut names: HashMap<&str, String> = HashMap::new();
    let mut env = Vec::new();
    let mut out = String::with_capacity(code.len());
    let mut quote = Quote::None;
    let mut comment = false;
    let mut rest = code;
    let escape = if shell == Shell::PowerShell { '`' } else { '\\' };

    while let Some(c) = rest.chars().next() {
        if let Some((tag, value)) = values.iter().find(|(tag, _)| rest.starts_with(tag.as_str())) {
            let name = names.entry(tag.as_str()).or_insert_with(|| {
                let name = format!("GITTER_PH_{}", env.len());
                env.push((name.clone(), value.clone()));
                name
            });
            out.push_str(&reference(shell, quote, name, value));
            rest = &rest[tag.len()..];
            continue;
        }

        let mut len = c.len_utf8();
        if comment {
            comment = c != '\n';
        } else if c == escape && quote != Quote::Single {
            // Keep an escaped character with its escape, unless it starts a placeholder.
            let next = &rest[len..];
            if !values.keys().any(|tag| next.starts_with(tag.as_str())) {
                len += next.chars().next().map_or(0, char::len_utf8);
            }
        } else {
            match (quote, c) {
                (Quote::None, '\'') => quote = Quote::Single,
                (Quote::None, '"') => quote = Quote::Double,
                (Quote::Single, '\'') | (Quote::Double, '"') => quote = Quote::None,
                (Quote::None, '#') => {
                    comment = out.chars().last().is_none_or(char::is_whitespace);
                }
                _ => {}
            }
        }
        out.push_str(&rest[..len]);
        rest = &rest[len..];
    }

    ShellRender { code: out, env }
}

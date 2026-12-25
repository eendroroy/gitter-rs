//! Placeholder rendering for fish.

use super::Cursor;

#[derive(Clone, Copy, PartialEq)]
enum Context {
    Script,
    /// `(...)` or `$(...)`, which starts afresh even inside double quotes.
    Substitution,
    Single,
    Double,
    Comment,
}

pub fn render(cur: &mut Cursor) {
    let mut stack = vec![Context::Script];

    while let Some(c) = cur.peek() {
        let context = *stack.last().expect("the script context is never closed");

        if let Some(tag) = cur.tag() {
            let text = match context {
                Context::Single => format!("'\"${}\"'", cur.variable(tag)),
                // Closing the string first keeps the text after it out of the variable name.
                Context::Double => format!("\"\"${}\"\"", cur.variable(tag)),
                _ => match cur.number(tag) {
                    Some(number) => number,
                    None => format!("\"${}\"", cur.variable(tag)),
                },
            };
            cur.replace(tag.len(), &text);
            continue;
        }

        // A `\` or `$` must not act on the reference that replaces the placeholder after it.
        if cur.tag_follows(c) {
            match (context, c) {
                (Context::Single | Context::Double, '\\') => {
                    cur.replace(1, "\\\\");
                    continue;
                }
                (_, '\\') => {
                    cur.replace(1, "");
                    continue;
                }
                (Context::Script | Context::Substitution | Context::Double, '$') => {
                    cur.replace(1, "\\$");
                    continue;
                }
                _ => {}
            }
        }

        match (context, c) {
            (Context::Comment, '\n')
            | (Context::Single, '\'')
            | (Context::Double, '"')
            | (Context::Substitution, ')') => {
                cur.copy(1);
                stack.pop();
            }
            (Context::Comment, _) => cur.copy_chars(1),
            (_, '\\') => cur.copy_chars(2),
            (Context::Single, _) => cur.copy_chars(1),
            (Context::Double, '$') if cur.rest().starts_with("$(") => {
                cur.copy(2);
                stack.push(Context::Substitution);
            }
            (Context::Double, _) => cur.copy_chars(1),
            (_, '\'' | '"' | '(') => {
                cur.copy(1);
                stack.push(match c {
                    '\'' => Context::Single,
                    '"' => Context::Double,
                    _ => Context::Substitution,
                });
            }
            (_, '#') if cur.at_token_start(";&|()") => {
                cur.copy(1);
                stack.push(Context::Comment);
            }
            _ => cur.copy_chars(1),
        }
    }
}

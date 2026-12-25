//! Placeholder rendering for elvish, whose strings never interpolate.

use super::Cursor;

#[derive(Clone, Copy)]
enum Context {
    Code,
    Single,
    Double,
    Comment,
}

pub fn render(cur: &mut Cursor) {
    let mut context = Context::Code;

    while let Some(c) = cur.peek() {
        if let Some(tag) = cur.tag() {
            let text = match context {
                Context::Single => format!("'$E:{}'", cur.variable(tag)),
                Context::Double => format!("\"$E:{}\"", cur.variable(tag)),
                Context::Code | Context::Comment => match cur.number(tag) {
                    Some(number) => number,
                    None => {
                        // An empty string keeps the text after it out of the variable name.
                        let joined = cur.rest()[tag.len()..]
                            .chars()
                            .next()
                            .is_some_and(|c| c.is_alphanumeric() || "_-:~".contains(c));
                        format!("$E:{}{}", cur.variable(tag), if joined { "''" } else { "" })
                    }
                },
            };
            cur.replace(tag.len(), &text);
            continue;
        }

        match (context, c) {
            (Context::Code, '$') if cur.tag_follows(c) => cur.replace(1, "'$'"),
            (Context::Double, '\\') if cur.tag_follows(c) => cur.replace(1, "\\\\"),
            (Context::Double, '\\') => cur.copy_chars(2),
            _ => {
                context = match (context, c) {
                    (Context::Code, '\'') => Context::Single,
                    (Context::Code, '"') => Context::Double,
                    (Context::Code, '#') if cur.at_token_start(";|(){}[]") => Context::Comment,
                    (Context::Single, '\'') | (Context::Double, '"') | (Context::Comment, '\n') => {
                        Context::Code
                    }
                    _ => context,
                };
                cur.copy_chars(1);
            }
        }
    }
}

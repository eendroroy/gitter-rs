//! Placeholder rendering for PowerShell.
//!
//! A single-quoted string cannot hold a variable, so one that contains a placeholder is rewritten
//! as the equivalent double-quoted string. Values are never pasted, whatever the quoting.

use super::Cursor;

#[derive(Clone, Copy, PartialEq)]
enum Context {
    Script,
    /// `(...)`, `$(...)` or `@(...)`, which starts afresh even inside a string.
    Group,
    Double,
    /// The body of an `@"..."@` string, where quotes are plain text.
    HereString,
    Comment,
}

fn is_single(c: char) -> bool {
    matches!(c, '\'' | '\u{2018}'..='\u{201B}')
}

fn is_double(c: char) -> bool {
    matches!(c, '"' | '\u{201C}'..='\u{201E}')
}

/// `text` as a single-quoted string.
pub fn quote(text: &str) -> String {
    let mut quoted = String::from("'");
    for c in text.chars() {
        quoted.push(c);
        if is_single(c) {
            quoted.push(c);
        }
    }
    quoted + "'"
}

pub fn render(cur: &mut Cursor) {
    scan(cur, Context::Script);
}

fn scan(cur: &mut Cursor, base: Context) {
    let mut stack = vec![base];

    while let Some(c) = cur.peek() {
        let context = *stack.last().expect("the base context is never closed");
        let in_string = matches!(context, Context::Double | Context::HereString);

        if let Some(tag) = cur.tag() {
            if in_string {
                let text = format!("${{env:{}}}", cur.variable(tag));
                cur.replace(tag.len(), &text);
            } else if let Some(number) = cur.number(tag) {
                cur.replace(tag.len(), &number);
            } else {
                word(cur);
            }
            continue;
        }
        // A backtick or `$` must not act on the reference that replaces the placeholder after it.
        if cur.tag_follows(c) && matches!(c, '`' | '$') {
            cur.replace(1, if c == '$' { "`$" } else { "" });
            continue;
        }

        match (context, c) {
            (Context::Comment, _) => {
                cur.copy_chars(1);
                if c == '\n' {
                    stack.pop();
                }
            }
            (_, '`') => cur.copy_chars(2),
            (_, '$') if cur.rest().starts_with("${") => {
                let len = cur.rest().find('}').map_or(2, |end| end + 1);
                cur.copy(len);
            }
            (_, '$') if cur.rest().starts_with("$(") => {
                cur.copy(2);
                stack.push(Context::Group);
            }
            (Context::HereString, _) => cur.copy_chars(1),
            (Context::Double, _) if is_double(c) => {
                if cur.rest().chars().nth(1).is_some_and(is_double) {
                    cur.copy_chars(2);
                } else {
                    cur.copy_chars(1);
                    stack.pop();
                }
            }
            (Context::Double, _) => cur.copy_chars(1),
            (_, '<') if cur.rest().starts_with("<#") => {
                let len = cur.rest().find("#>").map_or(cur.rest().len(), |end| end + 2);
                cur.copy(len);
            }
            (_, '#') if cur.at_token_start(";|&(){},=\0") => {
                cur.copy(1);
                stack.push(Context::Comment);
            }
            (_, '@') if here_string(cur) => {}
            (_, '(') => {
                cur.copy(1);
                stack.push(Context::Group);
            }
            (Context::Group, ')') => {
                cur.copy(1);
                stack.pop();
            }
            _ if is_single(c) => single_quoted(cur),
            _ => {
                cur.copy_chars(1);
                if is_double(c) {
                    stack.push(Context::Double);
                }
            }
        }
    }
}

/// Writes the placeholder here and the plain text joined to it as one double-quoted string:
/// after a closing quote PowerShell would read `.txt` as a property, not as more text.
fn word(cur: &mut Cursor) {
    cur.out.push('"');
    while let Some(c) = cur.peek() {
        if let Some(tag) = cur.tag() {
            let text = format!("${{env:{}}}", cur.variable(tag));
            cur.replace(tag.len(), &text);
        } else if c.is_alphanumeric() || "_-./\\:%~@".contains(c) {
            cur.copy_chars(1);
        } else {
            break;
        }
    }
    cur.out.push('"');
}

/// Copies a `'...'` string, rewriting it when it contains a placeholder.
fn single_quoted(cur: &mut Cursor) {
    let rest = cur.rest();
    let open = rest.chars().next().map_or(0, char::len_utf8);
    let mut end = rest.len();
    let mut chars = rest[open..].char_indices().peekable();
    while let Some((index, c)) = chars.next() {
        if is_single(c) && chars.next_if(|&(_, next)| is_single(next)).is_none() {
            end = open + index;
            break;
        }
    }
    let close = rest[end..].chars().next().map_or(0, char::len_utf8);

    if !cur.has_tag(&rest[open..end]) {
        cur.copy(end + close);
        return;
    }
    cur.replace(open, "\"");
    cur.within(end - open, |cur| expandable(cur, true));
    cur.replace(close, "\"");
}

/// Copies an `@'...'@` or `@"..."@` string, if one starts here.
fn here_string(cur: &mut Cursor) -> bool {
    let rest = cur.rest();
    let Some(quote) = rest.chars().nth(1).filter(|&c| is_single(c) || is_double(c)) else {
        return false;
    };
    let header = 1 + quote.len_utf8();
    let Some(line) = rest[header..].find('\n') else {
        return false;
    };
    if !rest[header..header + line].trim().is_empty() {
        return false;
    }

    let same_kind = if is_single(quote) { is_single } else { is_double };
    // The closing quote starts its own line, which may be the one right after the header.
    let body = header + line;
    let end = rest[body..]
        .match_indices('\n')
        .map(|(index, _)| body + index)
        .find(|&index| {
            let mut next = rest[index + 1..].chars();
            next.next().is_some_and(same_kind) && next.next() == Some('@')
        })
        .unwrap_or(rest.len());
    let closing = rest[end..].char_indices().nth(3).map_or(rest.len() - end, |(len, _)| len);

    if is_double(quote) {
        cur.copy(body);
        cur.within(end - body, |cur| scan(cur, Context::HereString));
        cur.copy(closing);
    } else if cur.has_tag(&rest[body..end]) {
        cur.replace(header, "@\"");
        cur.within(end - header, |cur| expandable(cur, false));
        cur.replace(closing, "\n\"@");
    } else {
        cur.copy(end + closing);
    }
    true
}

/// Copies literal text as the inside of a double-quoted string.
fn expandable(cur: &mut Cursor, doubled_quotes: bool) {
    while let Some(c) = cur.peek() {
        if let Some(tag) = cur.tag() {
            let text = format!("${{env:{}}}", cur.variable(tag));
            cur.replace(tag.len(), &text);
        } else if doubled_quotes && is_single(c) {
            cur.copy_chars(1);
            cur.replace(cur.peek().map_or(0, char::len_utf8), "");
        } else if is_double(c) {
            // PowerShell rejects an escaped quote when the string sits inside `"$(...)"`.
            cur.replace(c.len_utf8(), &format!("$([char]{})", u32::from(c)));
        } else {
            if matches!(c, '$' | '`') {
                cur.out.push('`');
            }
            cur.copy_chars(1);
        }
    }
}

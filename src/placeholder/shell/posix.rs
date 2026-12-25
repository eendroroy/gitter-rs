//! Placeholder rendering for bash and zsh.

use super::Cursor;

#[derive(Clone, Copy)]
enum Context {
    /// Commands up to `close`: the script itself, `$(...)`, `(...)` or backticks.
    /// `cases` counts open `case` statements, whose patterns end in an unpaired `)`.
    Code {
        close: Option<char>,
        start: usize,
        cases: usize,
    },
    /// `$((...))` or `((...))`, with the number of parentheses still open.
    Arithmetic {
        depth: usize,
    },
    /// `${...}`; `quoted` when it sits inside double quotes or a heredoc. There, an apostrophe is
    /// plain text in a default such as `${x:-it's}`, but still quotes in a pattern.
    Parameter {
        quoted: bool,
        apostrophes: bool,
    },
    Single,
    /// `$'...'`, where a backslash escapes.
    AnsiC,
    Double,
    HereDoc,
    Comment,
}

/// A heredoc whose body starts after the current line.
struct HereDoc {
    word: String,
    /// The delimiter is quoted, so the shell expands nothing in the body.
    literal: bool,
    strip_tabs: bool,
    /// Where the delimiter was written in the output.
    start: usize,
    end: usize,
}

pub fn render(cur: &mut Cursor) {
    scan(
        cur,
        Context::Code {
            close: None,
            start: 0,
            cases: 0,
        },
    );
}

fn scan(cur: &mut Cursor, base: Context) {
    let mut stack = vec![base];
    let mut heredocs: Vec<HereDoc> = Vec::new();

    while let Some(c) = cur.peek() {
        let context = *stack.last().expect("the base context is never closed");
        let quoted = matches!(
            context,
            Context::Double | Context::HereDoc | Context::Parameter { quoted: true, .. }
        );

        if let Some(tag) = cur.tag() {
            if let Context::Single | Context::AnsiC = context {
                let open = if matches!(context, Context::Single) { "'" } else { "$'" };
                if between_quotes(cur, tag, open) {
                    stack.pop();
                }
                continue;
            }
            let text = match context {
                _ if quoted => format!("${{{}}}", cur.variable(tag)),
                _ => match cur.number(tag) {
                    Some(number) => number,
                    None => format!("\"${{{}}}\"", cur.variable(tag)),
                },
            };
            cur.replace(tag.len(), &text);
            continue;
        }

        // A `\` or `$` must not act on the reference that replaces the placeholder after it.
        if cur.tag_follows(c) && !matches!(context, Context::Single) {
            match c {
                '\\' if quoted || matches!(context, Context::AnsiC) => {
                    cur.replace(1, "\\\\");
                    continue;
                }
                '\\' => {
                    cur.replace(1, "");
                    continue;
                }
                '$' if !matches!(context, Context::AnsiC) => {
                    cur.replace(1, "\\$");
                    continue;
                }
                _ => {}
            }
        }

        match (context, c) {
            (Context::Single | Context::AnsiC, '\'')
            | (Context::Double, '"')
            | (Context::Parameter { .. }, '}') => {
                cur.copy(1);
                stack.pop();
            }
            (Context::Single, _) => cur.copy_chars(1),
            (Context::Comment, '\n') => {
                stack.pop();
            }
            (Context::AnsiC, '\\') => cur.copy_chars(2),
            (Context::AnsiC, _) => cur.copy_chars(1),
            (_, '`') => {
                cur.copy(1);
                let open =
                    stack.iter().rposition(|c| matches!(c, Context::Code { close: Some('`'), .. }));
                match open {
                    Some(index) => stack.truncate(index),
                    None => stack.push(code_until('`', cur.pos)),
                }
            }
            (Context::Comment, _) => cur.copy_chars(1),
            (_, '\\') => cur.copy_chars(2),
            (_, '$') => {
                if let Some(opened) = expansion(cur, quoted) {
                    stack.push(opened);
                }
            }
            (Context::Double | Context::HereDoc, _) => cur.copy_chars(1),
            (Context::Parameter { apostrophes: true, .. }, '\'') => cur.copy(1),
            (_, '\'') => {
                cur.copy(1);
                stack.push(Context::Single);
            }
            (_, '"') => {
                cur.copy(1);
                stack.push(Context::Double);
            }
            (Context::Arithmetic { depth }, '(' | ')') => {
                cur.copy(1);
                stack.pop();
                let depth = if c == '(' { depth + 1 } else { depth - 1 };
                if depth > 0 {
                    stack.push(Context::Arithmetic { depth });
                }
            }
            (Context::Code { .. }, '#') if cur.at_token_start(";&|()`") => {
                cur.copy(1);
                stack.push(Context::Comment);
            }
            (Context::Code { start, .. }, '(') => {
                let before = &cur.code[start..cur.pos];
                if cur.rest().starts_with("((")
                    && (at_command(before) || before.trim_end().ends_with("for"))
                {
                    cur.copy(2);
                    stack.push(Context::Arithmetic { depth: 2 });
                } else {
                    cur.copy(1);
                    stack.push(code_until(')', cur.pos));
                }
            }
            (Context::Code { close, cases, .. }, ')') => {
                cur.copy(1);
                if cases == 0 && close == Some(')') {
                    stack.pop();
                }
            }
            (Context::Code { .. }, '<') if cur.rest().starts_with("<<<") => cur.copy(3),
            (Context::Code { .. }, '<') if cur.rest().starts_with("<<") => {
                heredocs.extend(heredoc_start(cur));
            }
            (Context::Code { .. }, '\n') => {
                cur.copy(1);
                let mut shift = 0;
                for doc in heredocs.drain(..) {
                    shift += heredoc_body(cur, &doc, shift);
                }
            }
            (Context::Code { close, start, cases }, 'c' | 'e') => {
                let command = at_command(&cur.code[start..cur.pos]);
                let cases = if command && cur.at_word("case") {
                    cases + 1
                } else if command && cur.at_word("esac") {
                    cases.saturating_sub(1)
                } else {
                    cases
                };
                cur.copy(1);
                stack.pop();
                stack.push(Context::Code { close, start, cases });
            }
            _ => cur.copy_chars(1),
        }
    }
}

/// Writes a placeholder found inside a string that `open` starts, between that string's two halves.
/// Returns whether the string ended with it. No empty `''` is left next to the reference: bash 5.3
/// misreads one in `case ${x:-''"$y"''} in`.
fn between_quotes<'a>(cur: &mut Cursor<'a>, tag: &'a str, open: &str) -> bool {
    if cur.out.ends_with(open) {
        cur.out.truncate(cur.out.len() - open.len());
    } else {
        cur.out.push('\'');
    }
    let text = format!("\"${{{}}}\"", cur.variable(tag));
    cur.replace(tag.len(), &text);

    let ended = cur.peek() == Some('\'');
    if ended {
        cur.replace(1, "");
    } else {
        cur.out.push_str(open);
    }
    ended
}

fn code_until(close: char, start: usize) -> Context {
    Context::Code {
        close: Some(close),
        start,
        cases: 0,
    }
}

/// Copies the start of a `$` expansion and returns the context it opens, if any.
fn expansion(cur: &mut Cursor, quoted: bool) -> Option<Context> {
    let rest = cur.rest();
    if rest.starts_with("$((") {
        cur.copy(3);
        Some(Context::Arithmetic { depth: 2 })
    } else if rest.starts_with("$(") {
        cur.copy(2);
        Some(code_until(')', cur.pos))
    } else if let Some(parameter) = rest.strip_prefix("${") {
        cur.copy(2);
        let operator = parameter
            .trim_start_matches(['#', '!'])
            .trim_start_matches(|c: char| c.is_alphanumeric() || "_@*[]".contains(c));
        let pattern = operator.starts_with(['#', '%', '/', '^', ',']);
        Some(Context::Parameter {
            quoted,
            apostrophes: quoted && !pattern,
        })
    } else if rest.starts_with("$'") && !quoted {
        cur.copy(2);
        Some(Context::AnsiC)
    } else {
        cur.copy(if rest.starts_with("$$") { 2 } else { 1 });
        None
    }
}

/// Whether a command name can start right after `before`.
fn at_command(before: &str) -> bool {
    let head = before.trim_end_matches([' ', '\t']);
    match head.chars().last() {
        None | Some('\n' | ';' | '&' | '|' | '(' | ')' | '`') => true,
        Some(_) if head.len() == before.len() => false,
        Some(_) => {
            let word = head
                .rsplit(|c: char| c.is_whitespace() || ";&|()`".contains(c))
                .next()
                .unwrap_or_default();
            ["then", "do", "else", "elif", "if", "while", "until", "time", "!", "{"].contains(&word)
        }
    }
}

/// Copies `<<` and its delimiter.
fn heredoc_start(cur: &mut Cursor) -> Option<HereDoc> {
    let rest = cur.rest();
    let strip_tabs = rest[2..].starts_with('-');
    let operator = 2 + usize::from(strip_tabs);
    let blanks = rest[operator..].len() - rest[operator..].trim_start_matches([' ', '\t']).len();

    let mut word = String::new();
    let mut literal = false;
    let mut quote = None;
    let mut len = 0;
    let mut chars = rest[operator + blanks..].chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.push(c),
            None if c.is_whitespace() || ";&|<>()".contains(c) => break,
            None if c == '\'' || c == '"' => {
                literal = true;
                quote = Some(c);
            }
            None if c == '\\' => {
                literal = true;
                if let Some(escaped) = chars.next() {
                    word.push(escaped);
                    len += escaped.len_utf8();
                }
            }
            None => word.push(c),
        }
        len += c.len_utf8();
    }

    cur.copy(operator + blanks);
    let start = cur.out.len();
    cur.copy(len);
    let end = cur.out.len();
    (len > 0).then_some(HereDoc {
        word,
        literal,
        strip_tabs,
        start,
        end,
    })
}

/// Renders the body of `doc` and its closing line. Returns by how much the output before the body
/// grew; `shift` is the same for the heredocs handled earlier on the same line.
fn heredoc_body(cur: &mut Cursor, doc: &HereDoc, shift: isize) -> isize {
    let rest = cur.rest();
    let mut body = rest.len();
    let mut closing = 0;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        let text = line.strip_suffix('\n').unwrap_or(line);
        let word = if doc.strip_tabs { text.trim_start_matches('\t') } else { text };
        if word == doc.word {
            body = offset;
            closing = text.len();
            break;
        }
        offset += line.len();
    }

    if !doc.literal {
        cur.within(body, |cur| scan(cur, Context::HereDoc));
        cur.copy(closing);
        return 0;
    }
    if !cur.has_tag(&rest[..body]) {
        cur.copy(body + closing);
        return 0;
    }

    // Nothing expands under a quoted delimiter: use a plain one and escape the body instead.
    let word = (0..)
        .map(|n| format!("GITTER_END_{n}"))
        .find(|word| !rest.contains(word.as_str()))
        .expect("an unused delimiter exists");
    let start = doc.start.saturating_add_signed(shift);
    let end = doc.end.saturating_add_signed(shift);
    cur.out.replace_range(start..end, &word);
    cur.within(body, |cur| {
        while let Some(c) = cur.peek() {
            if let Some(tag) = cur.tag() {
                let text = format!("${{{}}}", cur.variable(tag));
                cur.replace(tag.len(), &text);
                continue;
            }
            if matches!(c, '\\' | '$' | '`') {
                cur.out.push('\\');
            }
            cur.copy_chars(1);
        }
    });
    if closing > 0 {
        cur.replace(closing, &word);
    }
    word.len() as isize - (end - start) as isize
}

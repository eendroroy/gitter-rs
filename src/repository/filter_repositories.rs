use crate::repository::needed::Needed;
use crate::repository::repositories::Properties;
use crate::repository::{DAYS, HOURS, MINUTES, MONTHS, SECONDS, YEARS};
use crate::style::{one_line, show_controls, tip};
use crate::{print_error, print_warn};
use chrono::{DateTime, Duration, Local, NaiveDateTime, Utc};
use regex::Regex;
use std::sync::LazyLock;

static DURATION_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)(s|mi|h|d|mo|y)").unwrap());

/// A duration such as `1y3mo` or `30s`.
pub fn parse_duration_string(s: &str) -> Option<Duration> {
    let mut total_duration = Duration::zero();
    let mut matched_any = false;
    let mut matched_len = 0usize;

    for cap in DURATION_REGEX.captures_iter(s) {
        matched_any = true;
        matched_len += cap.get(0)?.as_str().len();
        let value = cap[1].parse::<i64>().ok()?;
        let unit = &cap[2];

        match unit {
            v if v == YEARS => total_duration += Duration::try_days(value.checked_mul(365)?)?,
            v if v == MONTHS => total_duration += Duration::try_days(value.checked_mul(30)?)?,
            v if v == DAYS => total_duration += Duration::try_days(value)?,
            v if v == HOURS => total_duration += Duration::try_hours(value)?,
            v if v == MINUTES => total_duration += Duration::try_minutes(value)?,
            v if v == SECONDS => total_duration += Duration::try_seconds(value)?,
            _ => return None,
        }
    }

    if matched_any && matched_len == s.len() {
        Some(total_duration)
    } else {
        None
    }
}

/// Whether `current` opens a quoted part of a clause. It does so only after `:` or `+`, so
/// `O'Brien` stays literal.
fn opens_quote(previous: char, current: char) -> bool {
    matches!(current, '"' | '\'') && matches!(previous, ':' | '+')
}

/// The value of a filter clause without its quotes.
struct FilterValue {
    text: String,
    /// The value starts or ends with an unquoted `+`, the wildcard. It is still part of `text`.
    leading: bool,
    trailing: bool,
}

impl FilterValue {
    /// Reads the text after the first `:` of a clause, where every quote is known to be closed.
    fn parse(value: &str) -> Self {
        let mut text = String::new();
        let mut trailing = false;
        let mut previous = ':';
        let mut chars = value.chars();
        while let Some(c) = chars.next() {
            if opens_quote(previous, c) {
                text.extend(chars.by_ref().take_while(|&quoted| quoted != c));
                trailing = false;
            } else {
                text.push(c);
                trailing = c == '+';
            }
            previous = c;
        }
        FilterValue {
            text,
            leading: value.starts_with('+'),
            trailing,
        }
    }

    fn condition(&self) -> FilterCondition {
        let text = self.text.as_str();
        if self.leading && self.trailing && text.len() > 2 {
            FilterCondition::Contains(text[1..text.len() - 1].to_string())
        } else if self.leading && text.len() > 1 {
            FilterCondition::EndsWith(text[1..].to_string())
        } else if self.trailing && text.len() > 1 {
            FilterCondition::StartsWith(text[..text.len() - 1].to_string())
        } else {
            FilterCondition::Exact(text.to_string())
        }
    }
}

#[derive(Debug, PartialEq)]
enum FilterType {
    Path,
    Name,
    Branch,
    Dirty,
    Bare,
    Language,
    Active,
    Ahead,
    Behind,
    Unpushed,
    Upstream,
    Label,
    Worktree,
    Stash,
    State,
    Remote,
    Author,
}

impl FilterType {
    fn from_prefix(prefix: &str) -> Option<Self> {
        Some(match prefix {
            "path" => FilterType::Path,
            "name" => FilterType::Name,
            "branch" => FilterType::Branch,
            "active" => FilterType::Active,
            "dirty" => FilterType::Dirty,
            "bare" => FilterType::Bare,
            "language" => FilterType::Language,
            "ahead" => FilterType::Ahead,
            "behind" => FilterType::Behind,
            "unpushed" => FilterType::Unpushed,
            "upstream" => FilterType::Upstream,
            "worktree" => FilterType::Worktree,
            "label" => FilterType::Label,
            "stash" => FilterType::Stash,
            "state" => FilterType::State,
            "remote" => FilterType::Remote,
            "author" => FilterType::Author,
            _ => return None,
        })
    }
}

#[derive(Debug, PartialEq)]
enum FilterCondition {
    Exact(String),
    StartsWith(String),
    EndsWith(String),
    Contains(String),
    ActiveLessThan(Duration),
    ActiveGreaterThan(Duration),
    ActiveExact(Duration),
    CountMoreThan(usize),
    CountLessThan(usize),
    CountExact(usize),
    Any,
}

#[derive(Debug, PartialEq)]
struct ParsedFilter {
    filter_type: FilterType,
    condition: FilterCondition,
    negate: bool,
}

impl ParsedFilter {
    fn parse(filter_clause: &str) -> Option<Self> {
        let mut negate = false;
        let mut clause = filter_clause;

        if clause.starts_with('!') {
            negate = true;
            clause = &clause[1..];
        }

        let (prefix, value_str) = clause.split_once(':')?;
        let prefix = prefix.trim();
        let value = FilterValue::parse(value_str);
        let value_str = value.text.as_str();

        let filter_type = FilterType::from_prefix(prefix)?;

        let condition = if filter_type == FilterType::Active {
            let (op, duration_str) = if let Some(stripped) = value_str.strip_prefix('<') {
                (Some('<'), stripped)
            } else if let Some(stripped) = value_str.strip_prefix('>') {
                (Some('>'), stripped)
            } else {
                (None, value_str)
            };

            let duration = parse_duration_string(duration_str)?;

            match op {
                Some('<') => FilterCondition::ActiveLessThan(duration),
                Some('>') => FilterCondition::ActiveGreaterThan(duration),
                None => FilterCondition::ActiveExact(duration),
                _ => return None,
            }
        } else if matches!(
            filter_type,
            FilterType::Ahead | FilterType::Behind | FilterType::Unpushed | FilterType::Stash
        ) {
            if value_str.is_empty() {
                FilterCondition::CountMoreThan(0)
            } else if let Some(n) = value_str.strip_prefix('>') {
                FilterCondition::CountMoreThan(n.parse().ok()?)
            } else if let Some(n) = value_str.strip_prefix('<') {
                FilterCondition::CountLessThan(n.parse().ok()?)
            } else {
                FilterCondition::CountExact(value_str.parse().ok()?)
            }
        } else if matches!(
            filter_type,
            FilterType::State | FilterType::Upstream | FilterType::Label | FilterType::Worktree
        ) && value_str.is_empty()
        {
            FilterCondition::Any
        } else if filter_type == FilterType::Path {
            // As in the output, where paths start with it.
            let plain = |path: String| path.strip_prefix("./").map(str::to_string).unwrap_or(path);
            match value.condition() {
                FilterCondition::Exact(path) => FilterCondition::Exact(plain(path)),
                FilterCondition::StartsWith(path) => FilterCondition::StartsWith(plain(path)),
                other => other,
            }
        } else {
            value.condition()
        };

        Some(ParsedFilter { filter_type, condition, negate })
    }

    fn matches(&self, repo_prop: &Properties) -> bool {
        let matched = match &self.filter_type {
            FilterType::Path => self.evaluate_condition(&repo_prop.relative_path),
            FilterType::Name => self.evaluate_condition(&repo_prop.name),
            FilterType::Branch => self.evaluate_condition(&repo_prop.branch),
            FilterType::Dirty => repo_prop.is_dirty,
            FilterType::Bare => repo_prop.is_bare,
            FilterType::Language => self.evaluate_condition(&repo_prop.top_lang),
            // Without an upstream there is no count, so nothing matches.
            FilterType::Ahead => self.evaluate_count(repo_prop.ahead.parse().ok()),
            FilterType::Behind => self.evaluate_count(repo_prop.behind.parse().ok()),
            FilterType::Unpushed => self.evaluate_count(repo_prop.unpushed.parse().ok()),
            FilterType::Upstream if self.condition == FilterCondition::Exact("gone".into()) => {
                !repo_prop.upstream_gone.is_empty()
            }
            FilterType::Upstream => self.evaluate_condition(&repo_prop.upstream),
            FilterType::Label if repo_prop.labels.is_empty() => self.evaluate_condition(""),
            FilterType::Label => {
                repo_prop.labels.iter().any(|label| self.evaluate_condition(label))
            }
            FilterType::Worktree => self.evaluate_condition(&repo_prop.main_name),
            FilterType::Stash => self.evaluate_count(Some(repo_prop.stash_count)),
            FilterType::State => self.evaluate_condition(&repo_prop.repo_state),
            FilterType::Remote if repo_prop.remotes.is_empty() => self.evaluate_condition(""),
            FilterType::Remote => {
                repo_prop.remotes.iter().any(|r| self.evaluate_condition(&r.fetch_url))
            }
            FilterType::Author => {
                self.evaluate_condition(&repo_prop.author_name)
                    || self.evaluate_condition(&repo_prop.author_email)
            }
            FilterType::Active => {
                let commit_time =
                    match ParsedFilter::parse_with_system_offset(&repo_prop.absolute_time) {
                        Some(dt) => dt,
                        _ => {
                            let name = one_line(&repo_prop.name);
                            if repo_prop.repo_path.as_os_str().is_empty() {
                                print_warn!("{name} is not cloned yet, so its age is unknown");
                            } else if repo_prop.absolute_time.is_empty() {
                                print_warn!("{name} has no commits, so its age is unknown");
                            } else {
                                print_warn!("{name} has a commit without a valid time");
                            }
                            return false;
                        }
                    };
                let now = Utc::now();
                let age = now.signed_duration_since(commit_time);

                match &self.condition {
                    FilterCondition::ActiveLessThan(duration) => age < *duration,
                    FilterCondition::ActiveGreaterThan(duration) => age > *duration,
                    FilterCondition::ActiveExact(duration) => {
                        let tolerance = Duration::minutes(1);
                        age >= *duration - tolerance && age <= *duration + tolerance
                    }
                    _ => false,
                }
            }
        };

        if self.negate { !matched } else { matched }
    }

    fn evaluate_condition(&self, target_string: &str) -> bool {
        match &self.condition {
            FilterCondition::Exact(s) => target_string == s,
            FilterCondition::StartsWith(s) => target_string.starts_with(s),
            FilterCondition::EndsWith(s) => target_string.ends_with(s),
            FilterCondition::Contains(s) => target_string.contains(s),
            FilterCondition::Any => !target_string.is_empty(),
            _ => false,
        }
    }

    fn evaluate_count(&self, count: Option<usize>) -> bool {
        count.is_some_and(|count| match self.condition {
            FilterCondition::CountMoreThan(n) => count > n,
            FilterCondition::CountLessThan(n) => count < n,
            FilterCondition::CountExact(n) => count == n,
            _ => false,
        })
    }

    fn parse_with_system_offset(s: &str) -> Option<DateTime<Utc>> {
        let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok()?;
        let local_offset = *Local::now().offset();
        let local_dt = naive.and_local_timezone(local_offset).single()?;
        Some(local_dt.with_timezone(&Utc))
    }
}

#[derive(Debug, PartialEq)]
enum Expression {
    Filter(ParsedFilter),
    Not(Box<Expression>),
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
}

impl Expression {
    fn needed(&self) -> Needed {
        match self {
            Expression::Filter(f) => match f.filter_type {
                FilterType::Branch => Needed::BRANCH,
                FilterType::Dirty => Needed::DIRTY,
                FilterType::Language => Needed::LANGUAGE,
                FilterType::Active | FilterType::Author => Needed::COMMIT,
                FilterType::Ahead | FilterType::Behind | FilterType::Upstream => Needed::TRACKING,
                FilterType::Unpushed => Needed::UNPUSHED,
                FilterType::Label => Needed::LABELS,
                FilterType::Stash => Needed::COUNTS,
                FilterType::State => Needed::STATE,
                FilterType::Remote => Needed::REMOTE,
                FilterType::Path | FilterType::Name | FilterType::Bare | FilterType::Worktree => {
                    Needed::NONE
                }
            },
            Expression::Not(expr) => expr.needed(),
            Expression::And(l, r) | Expression::Or(l, r) => l.needed() | r.needed(),
        }
    }

    fn evaluate(&self, repo_prop: &Properties) -> bool {
        match self {
            Expression::Filter(f) => f.matches(repo_prop),
            Expression::Not(expr) => !expr.evaluate(repo_prop),
            Expression::And(left, right) => left.evaluate(repo_prop) && right.evaluate(repo_prop),
            Expression::Or(left, right) => left.evaluate(repo_prop) || right.evaluate(repo_prop),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
enum Token {
    LParen,
    RParen,
    And,
    Or,
    Not,
    FilterClause(String),
    Eof,
}

struct Tokenizer<'a> {
    input: &'a str,
    start: usize, // of the latest token
    cursor: usize,
}

impl<'a> Tokenizer<'a> {
    fn new(input: &'a str) -> Self {
        Tokenizer { input, start: 0, cursor: 0 }
    }

    fn next_token(&mut self) -> Result<Token, String> {
        self.skip_whitespace();
        self.start = self.cursor;
        if self.cursor >= self.input.len() {
            return Ok(Token::Eof);
        }

        let c = self.current_char();
        match c {
            '(' => {
                self.advance();
                Ok(Token::LParen)
            }
            ')' => {
                self.advance();
                Ok(Token::RParen)
            }
            '&' => {
                self.advance();
                if self.cursor < self.input.len() && self.current_char() == '&' {
                    self.advance();
                    Ok(Token::And)
                } else {
                    Ok(Token::And)
                }
            }
            '|' => {
                self.advance();
                if self.cursor < self.input.len() && self.current_char() == '|' {
                    self.advance();
                    Ok(Token::Or)
                } else {
                    Ok(Token::Or)
                }
            }
            '!' => {
                self.advance();
                Ok(Token::Not)
            }
            _ => {
                let mut previous = '\0';
                while self.cursor < self.input.len() {
                    let current = self.current_char();
                    if current.is_whitespace()
                        || current == '('
                        || current == ')'
                        || current == '&'
                        || current == '|'
                        || current == '!'
                    {
                        break;
                    }
                    self.advance();
                    if opens_quote(previous, current) {
                        let Some(end) = self.input[self.cursor..].find(current) else {
                            return Err(format!("missing closing quote in {}", self.latest_on()));
                        };
                        self.cursor += end + 1;
                    }
                    previous = current;
                }
                let clause = self.input[self.start..self.cursor].to_string();
                Ok(Token::FilterClause(clause))
            }
        }
    }

    /// The input from the latest token on.
    fn latest_on(&self) -> &str {
        &self.input[self.start..]
    }

    fn current_char(&self) -> char {
        self.input[self.cursor..].chars().next().unwrap_or('\0')
    }

    fn advance(&mut self) {
        if self.cursor < self.input.len() {
            self.cursor += self.current_char().len_utf8();
        }
    }

    fn skip_whitespace(&mut self) {
        while self.cursor < self.input.len() && self.current_char().is_whitespace() {
            self.advance();
        }
    }
}

struct FilterParser<'a> {
    tokenizer: Tokenizer<'a>,
    current_token: Token,
}

impl<'a> FilterParser<'a> {
    fn new(input: &'a str) -> Result<Self, String> {
        let mut tokenizer = Tokenizer::new(input);
        let current_token = tokenizer.next_token()?;
        Ok(FilterParser { tokenizer, current_token })
    }

    fn consume(&mut self, expected: Token) -> Result<(), String> {
        if self.current_token == expected {
            self.current_token = self.tokenizer.next_token()?;
            Ok(())
        } else {
            Err(self.expected("`)`"))
        }
    }

    /// An error that shows the current token as the user typed it.
    fn expected(&self, what: &str) -> String {
        match &self.tokenizer.input[self.tokenizer.start..self.tokenizer.cursor] {
            "" => format!("expected {what} at the end"),
            found => format!("expected {what} but found `{found}`"),
        }
    }

    fn parse_primary(&mut self) -> Result<Expression, String> {
        match self.current_token.clone() {
            Token::LParen => {
                self.consume(Token::LParen)?;
                let expr = self.parse_expression()?;
                self.consume(Token::RParen)?;
                Ok(expr)
            }
            Token::Not => {
                self.consume(Token::Not)?;
                let expr = self.parse_primary()?;
                Ok(Expression::Not(Box::new(expr)))
            }
            Token::FilterClause(clause) => {
                let filter = ParsedFilter::parse(&clause).ok_or_else(|| invalid_clause(&clause))?;
                let expr = Expression::Filter(filter);
                self.current_token = self.tokenizer.next_token()?;
                Ok(expr)
            }
            _ => Err(self.expected("a clause such as `name:api`")),
        }
    }

    fn parse_and_expression(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_primary()?;
        while self.current_token == Token::And {
            self.consume(Token::And)?;
            let right = self.parse_primary()?;
            left = Expression::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_or_expression(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_and_expression()?;
        while self.current_token == Token::Or {
            self.consume(Token::Or)?;
            let right = self.parse_and_expression()?;
            left = Expression::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_expression(&mut self) -> Result<Expression, String> {
        self.parse_or_expression()
    }

    fn parse(&mut self) -> Result<Expression, String> {
        let expr = self.parse_expression()?;
        if self.current_token != Token::Eof {
            return Err(self.expected("`&&` or `||`"));
        }
        Ok(expr)
    }
}

/// Why `ParsedFilter::parse` refused a clause.
fn invalid_clause(clause: &str) -> String {
    match clause.split_once(':') {
        None => format!("`{clause}` has no prefix, as in `name:{clause}`"),
        Some((prefix, _)) if FilterType::from_prefix(prefix).is_none() => {
            format!("unknown prefix `{prefix}:`")
        }
        Some(_) => format!("`{clause}` has an invalid value"),
    }
}

/// A parsed filter expression.
pub struct Filter(Expression);

impl Filter {
    /// Properties the expression reads (name/path/bare are always available).
    pub fn needed(&self) -> Needed {
        self.0.needed()
    }

    pub fn matches(&self, props: &Properties) -> bool {
        self.0.evaluate(props)
    }
}

/// Parses the value of `--filter`, or exits with a message.
pub fn parse_filter(filter_str: &str) -> Filter {
    check_filter(filter_str).unwrap_or_else(|problem| {
        // Falling back to "no filter" would run commands in every repository.
        let advice = if filter_str.trim().is_empty() {
            "leave out --filter to select every repository"
        } else {
            "see `gitter help filters`"
        };
        print_error!("invalid filter: {}{}", show_controls(&problem), tip(advice));
        std::process::exit(2);
    })
}

/// Parses a filter, or returns what is wrong with it.
pub fn check_filter(filter_str: &str) -> Result<Filter, String> {
    if filter_str.trim().is_empty() {
        // Often a variable without a value. Running in every repository could do damage.
        return Err("it is empty".to_string());
    }
    let expression = FilterParser::new(filter_str).and_then(|mut parser| parser.parse());
    expression.map(Filter).map_err(|e| e.to_string())
}

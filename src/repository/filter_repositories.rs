use crate::repository::needed::Needed;
use crate::repository::repositories::Properties;
use crate::repository::{DAYS, HOURS, MINUTES, MONTHS, SECONDS, YEARS};
use crate::{print_error, print_warn};
use chrono::{DateTime, Duration, Local, NaiveDateTime, Utc};
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref DURATION_REGEX: Regex = Regex::new(r"(\d+)(s|mi|h|d|mo|y)").unwrap();
}

fn parse_duration_string(s: &str) -> Option<Duration> {
    let mut total_duration = Duration::zero();
    let mut matched_any = false;
    let mut matched_len = 0usize;

    for cap in DURATION_REGEX.captures_iter(s) {
        matched_any = true;
        matched_len += cap.get(0)?.as_str().len();
        let value = cap[1].parse::<i64>().ok()?;
        let unit = &cap[2];

        match unit {
            v if v == YEARS.trim() => total_duration += Duration::days(value * 365),
            v if v == MONTHS.trim() => total_duration += Duration::days(value * 30),
            v if v == DAYS.trim() => total_duration += Duration::days(value),
            v if v == HOURS.trim() => total_duration += Duration::hours(value),
            v if v == MINUTES.trim() => total_duration += Duration::minutes(value),
            v if v == SECONDS.trim() => total_duration += Duration::seconds(value),
            _ => return None,
        }
    }

    if matched_any && matched_len == s.len() {
        Some(total_duration)
    } else {
        None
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
        let value_str = value_str.trim();

        let filter_type = match prefix {
            "path" => FilterType::Path,
            "name" => FilterType::Name,
            "branch" => FilterType::Branch,
            "active" => FilterType::Active,
            "dirty" => FilterType::Dirty,
            "bare" => FilterType::Bare,
            "language" => FilterType::Language,
            _ => return None,
        };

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
        } else if value_str.starts_with('+') && value_str.ends_with('+') && value_str.len() > 2 {
            FilterCondition::Contains(value_str[1..value_str.len() - 1].to_string())
        } else if value_str.starts_with('+') && value_str.len() > 1 {
            FilterCondition::EndsWith(value_str[1..].to_string())
        } else if value_str.ends_with('+') && value_str.len() > 1 {
            FilterCondition::StartsWith(value_str[0..value_str.len() - 1].to_string())
        } else {
            FilterCondition::Exact(value_str.to_string())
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
            FilterType::Active => {
                let commit_time =
                    match ParsedFilter::parse_with_system_offset(&repo_prop.absolute_time) {
                        Some(dt) => dt,
                        _ => {
                            print_warn!(
                                "{} => {} Failed to parse timestamp",
                                repo_prop.name,
                                repo_prop.absolute_time
                            );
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
            _ => false,
        }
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
                FilterType::Active => Needed::COMMIT,
                FilterType::Path | FilterType::Name | FilterType::Bare => Needed::NONE,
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
    cursor: usize,
}

impl<'a> Tokenizer<'a> {
    fn new(input: &'a str) -> Self {
        Tokenizer { input, cursor: 0 }
    }

    fn next_token(&mut self) -> Result<Token, String> {
        self.skip_whitespace();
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
                let start = self.cursor;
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
                }
                let clause = self.input[start..self.cursor].to_string();
                Ok(Token::FilterClause(clause))
            }
        }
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
            Err(format!("Expected {:?}, but got {:?}", expected, self.current_token))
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
                let filter = ParsedFilter::parse(&clause)
                    .ok_or_else(|| format!("Invalid filter clause: {}", clause))?;
                let expr = Expression::Filter(filter);
                self.current_token = self.tokenizer.next_token()?;
                Ok(expr)
            }
            _ => Err(format!("Unexpected token: {:?}", self.current_token)),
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
            return Err(format!("Unexpected token at end of expression: {:?}", self.current_token));
        }
        Ok(expr)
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

/// Parses a filter; `None` means "no filtering" (empty or unusable tokenizer input).
pub fn parse_filter(filter_str: &str) -> Option<Filter> {
    if filter_str.is_empty() {
        return None;
    }

    let mut parser = match FilterParser::new(filter_str) {
        Ok(p) => p,
        Err(e) => {
            print_error!("Error initializing parser: {}", e);
            return None;
        }
    };

    match parser.parse() {
        Ok(expr) => Some(Filter(expr)),
        Err(e) => {
            print_error!("Error parsing filter expression: {}", e);
            std::process::exit(1);
        }
    }
}

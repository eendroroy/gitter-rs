//! Reads clauses, `&&`, `||`, `!` and parentheses.

use super::Expression;
use super::clause::{FilterType, ParsedFilter, opens_quote};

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

pub struct FilterParser<'a> {
    tokenizer: Tokenizer<'a>,
    current_token: Token,
}

impl<'a> FilterParser<'a> {
    pub fn new(input: &'a str) -> Result<Self, String> {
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

    pub fn parse(&mut self) -> Result<Expression, String> {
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
        Some(("has", _)) => {
            format!("`{clause}` needs a path in the repository, as in `has:Cargo.toml`")
        }
        Some(_) => format!("`{clause}` has an invalid value"),
    }
}

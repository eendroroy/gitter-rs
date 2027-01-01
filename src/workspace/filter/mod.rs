//! The filter of `--filter`.

mod clause;
mod matching;
mod parser;

use crate::repository::needed::Needed;
use crate::repository::properties::Properties;
use clause::ParsedFilter;
use parser::FilterParser;

#[derive(Debug, PartialEq)]
enum Expression {
    Filter(ParsedFilter),
    Not(Box<Expression>),
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
}

/// Why the age of the last commit is not known, if the filter asked for it. Completes a sentence that
/// starts with the name of the repository.
pub type UnknownAge = Option<&'static str>;

/// A parsed filter expression.
pub struct Filter(Expression);

impl Filter {
    /// Properties the expression reads (name/path/bare are always available, and `has` looks at the disk).
    pub fn needed(&self) -> Needed {
        self.0.needed()
    }

    /// Whether the filter can choose where to fetch, as fetching does not change what it reads.
    pub fn before_fetch(&self) -> bool {
        !self.needed().can_change_by_fetch()
    }

    /// With an unknown age, `active:` does not match. Then, the caller should say so.
    pub fn matches(&self, props: &Properties) -> (bool, UnknownAge) {
        let mut unknown_age = None;
        (self.0.evaluate(props, &mut unknown_age), unknown_age)
    }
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

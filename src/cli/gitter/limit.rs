use crate::repository::filter_repositories::parse_duration_string;
use std::fmt::{Display, Formatter};
use std::time::Duration;

/// The value of `--timeout`. Shown the way it is written, such as `1h30mi`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limit(pub Duration);

impl Limit {
    pub fn parse(text: &str) -> Result<Self, String> {
        let duration = parse_duration_string(text).and_then(|duration| duration.to_std().ok());
        match duration {
            Some(duration) if !duration.is_zero() => Ok(Limit(duration)),
            _ => Err("use a time such as 30s, 5mi or 1h30mi".to_string()),
        }
    }
}

impl Display for Limit {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let seconds = self.0.as_secs();
        let parts = [(seconds / 3600, "h"), (seconds / 60 % 60, "mi"), (seconds % 60, "s")];
        parts
            .iter()
            .filter(|(number, _)| *number > 0)
            .try_for_each(|(number, unit)| write!(f, "{number}{unit}"))
    }
}

#[cfg(test)]
mod tests {
    use super::Limit;

    #[test]
    fn limits_are_shown_as_they_are_written() {
        for text in ["30s", "5mi", "1h30mi", "2h5s"] {
            assert_eq!(Limit::parse(text).unwrap().to_string(), text);
        }
        assert_eq!(Limit::parse("90s").unwrap().to_string(), "1mi30s");
        for wrong in ["", "30", "5m", "0s", "s", "-1s", "1s x", "99999999999999999999s"] {
            assert!(Limit::parse(wrong).is_err(), "{wrong}");
        }
    }
}

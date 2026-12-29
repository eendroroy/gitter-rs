//! Ages, durations and sizes as text.

use chrono::Duration;
use regex::Regex;
use std::sync::LazyLock;

// Of ages, and of the durations in a filter such as `active:<2mo`.
pub const SECONDS: &str = "s";
pub const MINUTES: &str = "mi";
pub const HOURS: &str = "h";
pub const DAYS: &str = "d";
pub const MONTHS: &str = "mo";
pub const YEARS: &str = "y";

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

/// The unit at the end of an age such as `2 h`; empty for a text without one, such as `future`.
pub fn age_unit(age: &str) -> &str {
    age.rsplit_once(' ').map_or("", |(_, unit)| unit)
}

/// In the largest unit that fits, with at most one decimal: `512`, `120K`, `6.7M`.
pub fn humanize_size(bytes: usize) -> String {
    let mut value = bytes as f64;
    let mut unit = "";
    for next in ["K", "M", "G", "T"] {
        // What would be rounded to 1024 is one of the next unit.
        if (value * 10.0).round() < 10240.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    format!("{}{unit}", (value * 10.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::humanize_size;

    #[test]
    fn sizes_have_at_most_one_decimal() {
        const K: usize = 1024;
        for (bytes, expected) in [
            (0, "0"),
            (1, "1"),
            (1023, "1023"),
            (K, "1K"),
            (K + 512, "1.5K"),
            (120 * K, "120K"),
            // No decimal where it would be a zero.
            (2 * K + 20, "2K"),
            (7_041_024, "6.7M"),
            // Not `1024K` or `1024M`.
            (K * K - 1, "1M"),
            (1023 * K + 900, "1023.9K"),
            (K * K, "1M"),
            (K * K * K - 1, "1G"),
            (K * K * K, "1G"),
            (K * K * K * K, "1T"),
            (5000 * K * K * K * K, "5000T"),
        ] {
            assert_eq!(humanize_size(bytes), expected, "{bytes}");
        }
    }
}

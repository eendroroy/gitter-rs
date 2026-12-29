//! Ages and sizes as text.

// Of ages, and of the durations in a filter such as `active:<2mo`.
pub const SECONDS: &str = "s";
pub const MINUTES: &str = "mi";
pub const HOURS: &str = "h";
pub const DAYS: &str = "d";
pub const MONTHS: &str = "mo";
pub const YEARS: &str = "y";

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

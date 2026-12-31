use crate::repository::units::{DAYS, HOURS, MINUTES, MONTHS, SECONDS, YEARS};
use chrono::{DateTime, Utc};
use git2::Commit;

fn format_relative_time(commit_time_epoch: i64) -> (String, String) {
    let commit_time = match DateTime::from_timestamp(commit_time_epoch, 0) {
        Some(dt) => dt,
        None => return ("unknown".to_string(), "unknown".to_string()),
    };

    let now = Utc::now();
    let duration = now.signed_duration_since(commit_time);
    let seconds = duration.num_seconds();

    if seconds < 0 {
        return ("future".to_string(), "future".to_string());
    }

    let non_combined = if seconds < 90 {
        format!("{} {}", seconds, SECONDS)
    } else if seconds < 90 * 60 {
        let minutes = (seconds + 30) / 60;
        format!("{} {}", minutes, MINUTES)
    } else if seconds < 36 * 3600 {
        let hours = ((seconds / 60) + 30) / 60;
        format!("{} {}", hours, HOURS)
    } else if seconds < 70 * 86400 {
        let days = ((seconds / 3600) + 12) / 24;
        format!("{} {}", days, DAYS)
    } else if seconds < 360 * 86400 {
        let months = ((seconds / 86400) + 15) / 30;
        format!("{} {}", months, MONTHS)
    } else {
        let years = ((seconds / 86400) + 180) / 360;
        format!("{} {}", years, YEARS)
    };

    let combined = if seconds < 90 {
        format!("{} {}", seconds, SECONDS)
    } else if seconds < 90 * 60 {
        let minutes = (seconds + 30) / 60;
        format!("{} {}", minutes, MINUTES)
    } else if seconds < 36 * 3600 {
        let hours = ((seconds / 60) + 30) / 60;
        format!("{} {}", hours, HOURS)
    } else {
        let total_hours = seconds / 3600;
        let mut total_days = (total_hours + 12) / 24;

        let mut parts = Vec::new();

        let years = total_days / 360;
        if years > 0 {
            parts.push(format!("{} {}", years, YEARS));
            total_days %= 360;
        }

        let months = total_days / 30;
        if months > 0 {
            parts.push(format!("{} {}", months, MONTHS));
            total_days %= 30;
        }

        if total_days > 0 {
            parts.push(format!("{} {}", total_days, DAYS));
        }

        if parts.is_empty() { format!("1 {}", DAYS) } else { parts.join(" ") }
    };

    (non_combined, combined)
}

/// The age of a time in seconds since 1970, in one unit.
pub fn get_age(time: i64) -> String {
    format_relative_time(time).0
}

pub fn get_relative_time(commit: Option<&Commit>) -> (String, String) {
    commit
        .map(|commit| format_relative_time(commit.time().seconds()))
        .unwrap_or_default()
}

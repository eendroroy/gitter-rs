use crate::cli::processor::show_controls;
use crate::placeholder::processor::{render_placeholders, tags, unknown_placeholders};
use crate::print_error;
use crate::repository::repositories::Properties;
use crate::style::tip;

/// Also decides between repositories that are equal by another order.
pub const BY_PATH: &str = "{_nesting_}{_path:r_}{_name_}";

/// Short names for common orders. Where a filter has the same name, both mean the same detail.
const NAMES: [(&str, &str); 13] = [
    ("path", BY_PATH),
    ("name", "{_name_}"),
    ("branch", "{_branch:n_}"),
    ("author", "{_author:n_}"),
    ("language", "{_language_}"),
    ("remote", "{_remote:f_}"),
    ("time", "{_time:a_}"),
    ("size", "{_size_}"),
    ("commits", "{_commit:c_}"),
    ("ahead", "{_ahead_}"),
    ("behind", "{_behind_}"),
    ("unpushed", "{_unpushed_}"),
    ("stash", "{_stash:c_}"),
];

pub fn sort_names() -> impl Iterator<Item = &'static str> {
    NAMES.iter().map(|(name, _)| *name)
}

/// The template for the value of `--sort`, which may be one of the short names; exits with a
/// message when it is neither.
pub fn sort_template(sort: &str) -> &str {
    check_sort(sort).unwrap_or_else(|problem| {
        let names = sort_names().collect::<Vec<_>>().join(", ");
        let tip = tip(&format!("use a template such as `{{_name_}}`, or one of {names}"));
        print_error!("invalid sort order: {}{tip}", show_controls(problem));
        std::process::exit(2);
    })
}

/// The template for a sort order, or what is wrong with it.
pub fn check_sort(sort: &str) -> Result<&str, &str> {
    if let Some((_, template)) = NAMES.iter().find(|(name, _)| *name == sort) {
        return Ok(template);
    }
    // Text without a placeholder is the same for all repositories, and so would not sort them.
    let has_tags = tags(sort).next().is_some() || !unknown_placeholders(sort).is_empty();
    match has_tags {
        true => Ok(sort),
        false if sort.trim().is_empty() => Err("it is empty"),
        false => Err(sort),
    }
}

/// Ordered from first to last: what is missing, lower numbers, then text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SortValue {
    Missing,
    Number(i64),
    Text(String),
}

impl SortValue {
    fn new(key: &str, tag: &str, props: &Properties) -> Self {
        let number = match key {
            "size" => i64::try_from(props.size_bytes).ok(),
            "time:a" => props.timestamp,
            // An age, which is less for a later time.
            "time:r" | "time:rc" => props.timestamp.map(|time| -time),
            "nesting" | "branch:c" | "commit:c" | "remote:c" | "tag:c" | "worktree:c"
            | "stash:c" | "ahead" | "behind" | "unpushed" => {
                render_placeholders(tag, props).parse().ok()
            }
            _ => return SortValue::Text(render_placeholders(tag, props)),
        };
        number.map_or(SortValue::Missing, SortValue::Number)
    }
}

/// The values of the placeholders in `template`, to compare one after the other.
pub fn sort_key(template: &str, props: &Properties) -> Vec<SortValue> {
    let values = |template| tags(template).map(|(key, tag)| SortValue::new(key, tag, props));
    // By path, the working directory itself comes before what is below it.
    let below = SortValue::Number(i64::from(!props.is_workspace));
    let own = if template == BY_PATH { "" } else { template };
    values(own).chain([below]).chain(values(BY_PATH)).collect()
}

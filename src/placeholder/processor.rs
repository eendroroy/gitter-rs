use crate::placeholder::HOLDERS;
use crate::repository::needed::Needed;
use crate::repository::properties::Properties;
use crate::repository::property_lengths::PropertyLengths;
use regex::{Captures, Regex};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::LazyLock;

/// Anything that looks like a placeholder, even with characters that none has.
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{_[^{}\s]+?_\}").unwrap());
static PLACEHOLDER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{_([a-z:]+?)(?::(\d+))?_\}").unwrap());
static HOLDER_INDEX: LazyLock<HashMap<&'static str, usize>> = LazyLock::new(|| {
    HOLDERS
        .iter()
        .enumerate()
        .map(|(idx, holder)| (holder.tag.as_str(), idx))
        .collect()
});

fn evaluate_with<F>(base_string: &str, mut render: F) -> HashMap<String, String>
where
    F: FnMut(usize, &Captures) -> String,
{
    let mut evaluation = HashMap::new();

    for caps in PLACEHOLDER_RE.captures_iter(base_string) {
        let full_tag = caps.get(0).expect("group 0 is the whole match").as_str();

        if let Entry::Vacant(slot) = evaluation.entry(full_tag.to_string()) {
            let key = caps.get(1).expect("group 1 is not optional").as_str();
            if let Some(index) = HOLDER_INDEX.get(key) {
                slot.insert(render(*index, &caps));
            }
        }
    }

    evaluation
}

pub fn evaluate_placeholders(base_string: &str, status: &Properties) -> HashMap<String, String> {
    evaluate_with(base_string, |index, caps| (HOLDERS[index].value)(status, Some(caps)))
}

pub fn evaluate_placeholders_styled(
    base_string: &str,
    status: &Properties,
    lengths: Option<&PropertyLengths>,
) -> HashMap<String, String> {
    evaluate_with(base_string, |index, caps| (HOLDERS[index].status)(status, Some(caps), lengths))
}

/// One-pass placeholder rendering with a per-string cache to avoid duplicate holder evaluation.
pub fn render_placeholders(base_string: &str, status: &Properties) -> String {
    let mut cache: HashMap<String, String> = HashMap::new();

    PLACEHOLDER_RE
        .replace_all(base_string, |caps: &Captures| {
            let full_tag = caps.get(0).expect("group 0 is the whole match").as_str();
            if let Some(value) = cache.get(full_tag) {
                return value.clone();
            }

            let key = caps.get(1).expect("group 1 is not optional").as_str();
            if let Some(index) = HOLDER_INDEX.get(key) {
                let value = (HOLDERS[*index].value)(status, Some(caps));
                cache.insert(full_tag.to_string(), value.clone());
                value
            } else {
                full_tag.to_string()
            }
        })
        .into_owned()
}

pub fn replace_placeholders(base_string: &str, evaluation: &HashMap<String, String>) -> String {
    PLACEHOLDER_RE
        .replace_all(base_string, |caps: &Captures| {
            let full_tag = caps.get(0).expect("group 0 is the whole match").as_str();

            match evaluation.get(full_tag) {
                Some(evaluated_value) => evaluated_value.clone(),
                None => full_tag.to_string(),
            }
        })
        .into_owned()
}

/// The key and the whole tag of every placeholder in `text`, such as `hash` and `{_hash:8_}`.
pub fn tags(text: &str) -> impl Iterator<Item = (&str, &str)> {
    PLACEHOLDER_RE.captures_iter(text).filter_map(|caps| {
        let (tag, key) = (caps.get(0)?.as_str(), caps.get(1)?.as_str());
        HOLDER_INDEX.contains_key(key).then_some((key, tag))
    })
}

/// Properties that must be computed to render every placeholder found in `text`.
pub fn needed_for(text: &str) -> Needed {
    PLACEHOLDER_RE.captures_iter(text).fold(Needed::NONE, |acc, caps| {
        acc | Needed::for_tag(caps.get(1).expect("group 1 is not optional").as_str())
    })
}

/// Tags in `text` that no placeholder has, each once. They are left as they are when rendering.
pub fn unknown_placeholders(text: &str) -> Vec<&str> {
    let mut unknown = Vec::new();
    for tag in TAG_RE.find_iter(text).map(|tag| tag.as_str()) {
        let known = PLACEHOLDER_RE
            .captures(tag)
            .and_then(|caps| caps.get(1))
            .is_some_and(|key| HOLDER_INDEX.contains_key(key.as_str()));
        if !known && !unknown.contains(&tag) {
            unknown.push(tag);
        }
    }
    unknown
}

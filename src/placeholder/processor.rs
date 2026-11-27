use crate::placeholder::HOLDERS;
use crate::repository::needed::Needed;
use crate::repository::repositories::{Properties, PropertyLengths};
use lazy_static::lazy_static;
use regex::{Captures, Regex};
use std::collections::hash_map::Entry;
use std::collections::HashMap;

lazy_static! {
    static ref PLACEHOLDER_RE: Regex = Regex::new(r"\{_([a-z:]+?)(?::(\d+))?_\}").unwrap();
    static ref HOLDER_INDEX: HashMap<String, usize> = HOLDERS
        .iter()
        .enumerate()
        .map(|(idx, holder)| (holder.tag.clone(), idx))
        .collect();
}

pub fn evaluate_placeholders(base_string: &str, status: &Properties) -> HashMap<String, String> {
    let mut evaluation = HashMap::new();

    for caps in PLACEHOLDER_RE.captures_iter(base_string) {
        let full_tag = caps.get(0).unwrap().as_str();

        if let Entry::Vacant(slot) = evaluation.entry(full_tag.to_string()) {
            let key = caps.get(1).unwrap().as_str();
            if let Some(index) = HOLDER_INDEX.get(key) {
                let holder = &HOLDERS[*index];
                let value = (holder.value)(status, Some(&caps));
                slot.insert(value);
            }
        }
    }

    evaluation
}

pub fn evaluate_placeholders_styled(
    base_string: &str,
    status: &Properties,
    lengths: Option<&PropertyLengths>,
) -> HashMap<String, String> {
    let mut evaluation = HashMap::new();

    for caps in PLACEHOLDER_RE.captures_iter(base_string) {
        let full_tag = caps.get(0).unwrap().as_str();
        if let Entry::Vacant(slot) = evaluation.entry(full_tag.to_string()) {
            let key = caps.get(1).unwrap().as_str();
            if let Some(index) = HOLDER_INDEX.get(key) {
                let holder = &HOLDERS[*index];
                let value = (holder.status)(status, Some(&caps), lengths);
                slot.insert(value);
            }
        }
    }
    evaluation
}

pub fn replace_placeholders(base_string: &str, evaluation: &HashMap<String, String>) -> String {
    PLACEHOLDER_RE
        .replace_all(base_string, |caps: &Captures| {
            let full_tag = caps.get(0).unwrap().as_str();

            match evaluation.get(full_tag) {
                Some(evaluated_value) => evaluated_value.clone(),
                None => full_tag.to_string(),
            }
        })
        .into_owned()
}

/// Properties that must be computed to render every placeholder found in `text`.
pub fn needed_for(text: &str) -> Needed {
    PLACEHOLDER_RE
        .captures_iter(text)
        .fold(Needed::NONE, |acc, caps| acc | Needed::for_tag(caps.get(1).unwrap().as_str()))
}

use crate::contract::View;
use crate::placeholder::processor::{
    evaluate_placeholders_styled, needed_for, replace_placeholders,
};
use crate::println;
use crate::repository::needed::Needed;
use crate::repository::properties::Properties;
use crate::repository::property_lengths::PropertyLengths;

/// The details that the line reads, or none if it is hidden.
pub fn needed_for_info(view: &View) -> Needed {
    if view.shows_info { needed_for(&view.template) } else { Needed::NONE }
}

pub fn print_info_line(view: &View, status: &Properties, lengths: PropertyLengths) {
    println!("{}", get_info_line(&view.template, status, lengths, view.align));
}

pub fn get_info_line(
    template: &str,
    status: &Properties,
    lengths: PropertyLengths,
    align: bool,
) -> String {
    let lengths_context = align.then_some(&lengths);
    let evaluation = evaluate_placeholders_styled(template, &status.shown(), lengths_context);
    let mut line = String::new();
    // Of the spaces before and after an empty value, only the wider ones are kept.
    let (mut spaces, mut widest) = (0, 0);
    for segment in template.split(' ') {
        let rendered = replace_placeholders(segment, &evaluation);
        if !rendered.is_empty() {
            if !line.is_empty() {
                line.push_str(&" ".repeat(widest.max(spaces)));
            }
            line.push_str(&rendered);
            (spaces, widest) = (0, 0);
        } else if !segment.is_empty() {
            (spaces, widest) = (0, widest.max(spaces));
        }
        spaces += 1;
    }
    // Before the forced spaces, which may be wanted at the end too.
    line.trim_end().replace("\\s", " ")
}

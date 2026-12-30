use crate::cli::command_line::BoolChoice;
use crate::placeholder::processor::{evaluate_placeholders_styled, replace_placeholders};
use crate::println;
use crate::repository::properties::Properties;
use crate::repository::property_lengths::PropertyLengths;

pub fn print_info_line(
    template: &str,
    status: &Properties,
    lengths: Option<PropertyLengths>,
    align: &BoolChoice,
    show_info: &BoolChoice,
) {
    if show_info == &BoolChoice::Always {
        println!("{}", get_info_line(template, status, lengths, align));
    }
}

pub fn get_info_line(
    template: &str,
    status: &Properties,
    lengths: Option<PropertyLengths>,
    align: &BoolChoice,
) -> String {
    let lengths_context = if align == &BoolChoice::Always { lengths.as_ref() } else { None };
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

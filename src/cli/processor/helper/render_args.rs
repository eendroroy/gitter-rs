use crate::placeholder::processor::{evaluate_placeholders, replace_placeholders};
use crate::repository::repositories::Properties;

/// Renders placeholders for argument vectors while preserving original argument boundaries.
pub fn render_template_args(args: &[String], props: &Properties) -> Vec<String> {
    let joined = args.join(" ");
    let evaluation = evaluate_placeholders(&joined, props);

    args.iter().map(|arg| replace_placeholders(arg, &evaluation)).collect()
}


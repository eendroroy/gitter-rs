use super::file::read_script;
use crate::STYLE;
use crate::cli::{ScriptArgs, resolve_shell, shell_bin};
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::execute::run_per_repo;
use crate::find::find_repos;
use crate::placeholder::processor::needed_for;
use crate::placeholder::render_args::render_template_args;
use crate::placeholder::shell::{quote_powershell, render_shell};
use crate::print::{needed_for_info, show};
use crate::program::command;
use crate::style::command_line;

/// Arguments that make the shell run the code in `script`, which was read from `path`, with `args`.
fn shell_eval_args(bin: &str, script: &str, path: &str, args: &[String]) -> Vec<String> {
    let (code, before_args) = match bin {
        "powershell" | "pwsh" => {
            // Anything after the code would be run as part of it.
            let quoted = quote_powershell(script);
            let code = if args.is_empty() {
                format!("Invoke-Expression {quoted}")
            } else {
                let args: Vec<_> = args.iter().map(|arg| quote_powershell(arg)).collect();
                format!("& ([scriptblock]::Create({quoted})) {}", args.join(" "))
            };
            return vec!["-Command".to_string(), code];
        }
        "elvish" => (format!("eval '{}'", script.replace("'", "''")), None),
        "fish" => (script.to_string(), Some("--")),
        _ => (script.to_string(), Some(path)), // `$0`
    };
    let mut all = vec!["-c".to_string(), code];
    if !args.is_empty() {
        all.extend(before_args.map(str::to_string));
        all.extend_from_slice(args);
    }
    all
}

pub async fn script_processed(
    search: Search,
    view: &View,
    how: &HowToRun,
    scpt: &ScriptArgs,
) -> Result<Outcome, Stop> {
    let shell = resolve_shell(scpt.shell);
    let bin = shell_bin(shell);

    let (script_path, bytes) = read_script(&scpt.path)?;
    let Ok(original) = String::from_utf8(bytes) else {
        let path = scpt.path.display();
        return Err(Stop::failed(format!("script {path} is not valid UTF-8")));
    };
    let search = Search {
        needed: needed_for_info(view) | needed_for(&original) | needed_for(&scpt.args.join(" ")),
        ..search
    };
    let repos = find_repos(&search).await?;

    let mut show = show(&search, view, how, &repos);
    run_per_repo(&search, how, &repos, show.as_mut(), |status| {
        let (code, env) = render_shell(&original, shell, status);
        let path = script_path.to_string_lossy().into_owned();
        let args = render_template_args(&scpt.args, status);
        let bin_args = shell_eval_args(bin, &code, &path, &args);

        let shown_args = render_template_args(&scpt.args, &status.without_passwords());
        let shown = format!(
            "{} {}",
            command_line(bin, &[&[path], &shown_args[..]].concat()),
            STYLE.note.apply("# with placeholders filled in")
        );
        let mut command = command(bin, &bin_args, &status.repo_path);
        env.export(&mut command);

        (shown, command)
    })
}

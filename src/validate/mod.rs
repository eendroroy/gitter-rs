//! Refuses what the request alone shows to be wrong, before a repository, a metafile or a script is
//! read, and before anything is done.

mod meta;
mod selection;

use crate::cli::args::{BoolChoice, GitterCommand, HowArgs, MetaCommand, OutputArgs, RepoArgs};
use crate::contract::{Checked, Fetch, HowToRun, Request, Search, Selection, Stop, View};
use crate::repository::needed::Needed;
use meta::{check_add, check_label};
use selection::{filter, sort_order};

pub fn validate(request: Request) -> Result<Checked, Stop> {
    let Request {
        command,
        repo,
        output,
        how,
        escaped,
    } = request;
    let selection = check(&command, &repo)?;
    let view = view(&repo, &output, &how);
    let search = Search {
        directory: repo.directory,
        max_depth: repo.max_depth,
        worktrees: repo.worktrees,
        failed: repo.failed,
        selection,
        metafile: None,
        needed: Needed::NONE,
        fetch: Fetch::default(),
    };
    Ok(Checked {
        command,
        search,
        view,
        how: how_to_run(&output, &how),
        escaped,
    })
}

fn view(repo: &RepoArgs, output: &OutputArgs, how: &HowArgs) -> View {
    // `--plain` only changes the default, so that it never overrules another option.
    let shows = |choice: &Option<BoolChoice>| {
        choice.as_ref().map_or(!how.plain, |choice| *choice == BoolChoice::Always)
    };
    // A dry run has no results.
    let groups = how.group && !how.dry_run;
    View {
        template: repo.info_template.clone(),
        align: repo.align == BoolChoice::Always,
        shows_info: !how.json && !groups && shows(&output.show_info),
        shows_command: shows(&output.show_command),
        json: how.json,
        groups,
    }
}

fn how_to_run(output: &OutputArgs, how: &HowArgs) -> HowToRun {
    let jobs = how.jobs.map_or(1, usize::from);
    HowToRun {
        dry_run: how.dry_run,
        jobs,
        fail_fast: how.fail_fast,
        accepted: how.ok_status.unwrap_or_default(),
        timeout: how.timeout,
        quiet: output.quiet,
        // Also with a time limit: a command that waits for input, or a pager, would only run into
        // it.
        captured: how.json || how.group || how.hide_empty || jobs > 1 || how.timeout.is_some(),
        hides_empty: how.hide_empty,
    }
}

/// Checks only what the command uses. A default from a configuration file must not stop one that has
/// no use for it.
fn check(command: &GitterCommand, repo: &RepoArgs) -> Result<Selection, Stop> {
    match command {
        GitterCommand::List(_)
        | GitterCommand::Git(_)
        | GitterCommand::Exec(_)
        | GitterCommand::Script(_)
        | GitterCommand::Tidy(_) => searched(repo),
        GitterCommand::Meta(args) => match &args.command {
            None | Some(MetaCommand::Status(_) | MetaCommand::Dump(_)) => searched(repo),
            Some(MetaCommand::List(_) | MetaCommand::Sync(_)) => recorded(repo),
            Some(MetaCommand::Label(args) | MetaCommand::Unlabel(args)) => {
                check_label(repo, args)?;
                recorded(repo)
            }
            Some(MetaCommand::Add(args)) => {
                check_add(args)?;
                Ok(Selection::default())
            }
            Some(MetaCommand::Init(_) | MetaCommand::Remove(_)) => Ok(Selection::default()),
        },
        GitterCommand::Run(_)
        | GitterCommand::Completion(_)
        | GitterCommand::Man(_)
        | GitterCommand::Help(_) => Ok(Selection::default()),
    }
}

/// For a command that looks for repositories.
fn searched(repo: &RepoArgs) -> Result<Selection, Stop> {
    let sort = sort_order(repo)?;
    Ok(Selection {
        filter: filter(repo)?,
        sort,
        reverse: repo.reverse,
    })
}

/// For a command that takes them from the metafile, in the order that they have there.
fn recorded(repo: &RepoArgs) -> Result<Selection, Stop> {
    Ok(Selection {
        filter: filter(repo)?,
        ..Selection::default()
    })
}

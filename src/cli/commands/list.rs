use crate::STYLE;
use crate::cli::command_line::{BoolChoice, ListArgs, RepoArgs};
use crate::cli::find::{Fetch, fetch_and_find_repos, note_if_none, warn_unknown_placeholders};
use crate::cli::print::{print_details, print_info_line, print_tree, to_json};
use crate::contract::{Outcome, Selection, Stop};
use crate::print_warn;
use crate::println;
use crate::repository::needed::Needed;
use crate::style::Palette;
use crate::workspace::repositories::Unreadable;

pub async fn list(
    repo: &RepoArgs,
    selection: &Selection,
    args: &ListArgs,
) -> Result<Outcome, Stop> {
    let needed = if args.json || args.long { Needed::ALL } else { Needed::NONE };
    let info = needed == Needed::NONE;
    let fetch = Fetch {
        args: args.fetch,
        quiet: args.json,
        ..Default::default()
    };
    let repos = fetch_and_find_repos(repo, selection, fetch, info, needed).await?;
    // Only a warning, as the others can still be shown.
    for Unreadable { props, reason } in &repos.unreadable {
        print_warn!("{} {reason}", props.shown_repo());
    }

    if args.json {
        let all: Vec<_> = repos.props.iter().map(to_json).collect();
        println!("{:#}", serde_json::Value::from(all));
        return Ok(Outcome::Good);
    }

    note_if_none(repo, &repos);
    if args.long {
        let style = Palette::default();
        for (index, props) in repos.props.iter().enumerate() {
            if index > 0 {
                println!();
            }
            print_details(props, &style);
        }
        return Ok(Outcome::Good);
    }

    warn_unknown_placeholders("--info-template", &repo.info_template);
    if args.tree {
        if !repos.props.is_empty() {
            print_tree(&repos, repo, &STYLE);
        }
        return Ok(Outcome::Good);
    }
    repos.props.iter().for_each(|status| {
        print_info_line(
            &repo.info_template,
            status,
            Some(repos.lens),
            &repo.align,
            &BoolChoice::Always,
        );
    });
    Ok(Outcome::Good)
}

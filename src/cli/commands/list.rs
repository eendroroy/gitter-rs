use crate::STYLE;
use crate::cli::command_line::ListArgs;
use crate::cli::find::{find_repos, note_if_none, warn_unknown_placeholders};
use crate::cli::print::{print_details, print_info_line, print_tree, to_json};
use crate::contract::{Fetch, Outcome, Search, Stop, View};
use crate::placeholder::processor::needed_for;
use crate::print_warn;
use crate::println;
use crate::repository::needed::Needed;
use crate::style::Palette;
use crate::workspace::repositories::Unreadable;

pub async fn list(search: Search, view: &View, args: &ListArgs) -> Result<Outcome, Stop> {
    let needed = if args.json || args.long {
        Needed::ALL
    } else {
        needed_for(&view.template)
    };
    let fetch = Fetch {
        args: args.fetch,
        quiet: args.json,
        ..Default::default()
    };
    let search = Search { needed, fetch, ..search };
    let repos = find_repos(&search).await?;
    // Only a warning, as the others can still be shown.
    for Unreadable { props, reason } in &repos.unreadable {
        print_warn!("{} {reason}", props.shown_repo());
    }

    if args.json {
        let all: Vec<_> = repos.props.iter().map(to_json).collect();
        println!("{:#}", serde_json::Value::from(all));
        return Ok(Outcome::Good);
    }

    note_if_none(&search, &repos);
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

    warn_unknown_placeholders("--info-template", &view.template);
    if args.tree {
        if !repos.props.is_empty() {
            print_tree(&repos, view, &search.selection, &STYLE);
        }
        return Ok(Outcome::Good);
    }
    repos.props.iter().for_each(|status| print_info_line(view, status, repos.lens));
    Ok(Outcome::Good)
}

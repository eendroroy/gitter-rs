use crate::STYLE;
use crate::cli::gitter::{BoolChoice, ListArgs, RepoArgs};
use crate::cli::processor::helper::{fetch, find_repos, note_if_none, warn_unknown_placeholders};
use crate::repository::json::to_json;
use crate::repository::needed::Needed;
use crate::repository::print_details::print_details;
use crate::repository::print_info::print_info_line;
use crate::repository::print_tree::print_tree;
use crate::style::Palette;
use anstream::println;

pub async fn list(repo: &RepoArgs, args: &ListArgs) {
    fetch(repo, &args.fetch, []);
    let needed = if args.json || args.long { Needed::ALL } else { Needed::NONE };
    let repos = find_repos(repo, needed == Needed::NONE, needed).await;

    if args.json {
        let all: Vec<_> = repos.props.iter().map(to_json).collect();
        println!("{:#}", serde_json::Value::from(all));
        return;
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
        return;
    }

    warn_unknown_placeholders("--info-template", &repo.info_template);
    if args.tree {
        if !repos.props.is_empty() {
            print_tree(&repos, repo, &STYLE);
        }
        return;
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
}

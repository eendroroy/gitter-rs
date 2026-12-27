use crate::cli::gitter::{BoolChoice, ListArgs, RepoArgs};
use crate::cli::processor::helper::find_repos;
use crate::repository::json::to_json;
use crate::repository::needed::Needed;
use crate::repository::print_info::print_info_line;
use anstream::println;

pub async fn list(repo: &RepoArgs, args: &ListArgs) {
    let needed = if args.json { Needed::ALL } else { Needed::NONE };
    let repos = find_repos(repo, needed).await;

    if args.json {
        let all: Vec<_> = repos.props.iter().map(to_json).collect();
        println!("{:#}", serde_json::Value::from(all));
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

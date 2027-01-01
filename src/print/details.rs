use crate::println;
use crate::repository::properties::Properties;
use crate::repository::shown::or_missing;
use crate::style::{Palette, display_width, padding};

/// The path of a repository, and below it a labelled line for each of its details.
pub fn print_details(props: &Properties, style: &Palette) {
    let p = &props.shown();
    let field = |label: &str, value: &str| {
        println!("  {}{}  {value}", style.detail.apply(label), padding(label, 8));
    };
    let optional = |value: &str| style.missing.apply(or_missing(value));

    println!("{}", style.repo(&p.shown_repo()));
    field("path", &p.repo_path.to_string_lossy());
    if !p.worktree_of.is_empty() {
        field("main", &format!("{}  this is a linked worktree of it", style.repo(&p.shown_main())));
    }

    let branch_style = match p {
        _ if p.on_branch => &style.branch,
        _ if p.is_detached => &style.detached,
        _ => &style.missing,
    };
    field("branch", &branch_style.apply(p.branch_text()));
    let default = match p.default_branch.as_str() {
        "" => optional(""),
        name => style.branch.apply(name),
    };
    field("default", &default);
    if !p.upstream_gone.is_empty() {
        field("upstream", &format!("{}  deleted", style.upstream.apply(&p.upstream_gone)));
    } else if p.upstream.is_empty() {
        field("upstream", &optional(""));
    } else {
        let upstream = style.upstream.apply(&p.upstream);
        // Empty if the upstream branch does not exist.
        if p.ahead.is_empty() {
            field("upstream", &upstream);
        } else {
            field("upstream", &format!("{upstream}  {} ahead, {} behind", p.ahead, p.behind));
        }
    }
    field("status", &status(p, style));

    if p.commit_hash.is_empty() {
        for label in ["commit", "author", "date"] {
            field(label, &optional(""));
        }
    } else {
        let hash = style.commit_hash.apply(&p.commit_hash[..p.commit_hash.len().min(8)]);
        field("commit", format!("{hash}  {}", p.commit_summary).trim_end());
        field("author", &person(&p.author_name, &p.author_email, style));
        field("date", &format!("{}  {} ago", p.absolute_time, p.relative_time.trim()));
    }

    match p.unreleased.as_str() {
        "" => field("release", &style.missing.apply(p.release_text())),
        count => {
            let word = if count == "1" { "commit" } else { "commits" };
            field(
                "release",
                &format!("{}  {count} {word} since", style.upstream.apply(&p.release)),
            );
        }
    }

    let width = p.remotes.iter().map(|remote| display_width(&remote.name)).max().unwrap_or(0);
    for (index, remote) in p.remotes.iter().enumerate() {
        let name = style.remote_name.apply(&remote.name) + &padding(&remote.name, width);
        let mut line = format!("{name}  {}", or_missing(&remote.fetch_url));
        if !remote.push_url.is_empty() && remote.push_url != remote.fetch_url {
            line += &format!("  (push: {})", remote.push_url);
        }
        field(if index == 0 { "remote" } else { "" }, &line);
    }
    if p.remotes.is_empty() {
        field("remote", &optional(""));
    }

    if !p.remote_web.is_empty() {
        field("web", &p.remote_web);
    }
    match p.fetched_age.as_str() {
        "" => field("fetched", &optional("")),
        age => field("fetched", &format!("{age} ago")),
    }

    let counts = [
        (p.commit_count, "commit", "commits"),
        (p.contributor_count, "contributor", "contributors"),
        (p.branch_count, "branch", "branches"),
        (p.tag_count, "tag", "tags"),
        (p.stash_count, "stash", "stashes"),
        (p.worktree_count, "linked worktree", "linked worktrees"),
    ];
    let counts = counts.map(|(n, one, many)| format!("{n} {}", if n == 1 { one } else { many }));
    field("counts", &counts.join(", "));
    if p.languages.is_empty() {
        field("code", &optional(""));
    } else {
        let languages = p.languages.iter().map(|(name, lines)| format!("{name} {lines}"));
        let languages = languages.collect::<Vec<_>>().join(", ");
        let word = if p.lines_of_code() == 1 { "line" } else { "lines" };
        field("code", &format!("{} {word}  {languages}", p.lines_of_code()));
    }
    if !p.labels.is_empty() {
        field("labels", &style.labels.apply(&p.labels.join(", ")));
    }
    field("size", or_missing(&p.repo_size));
    field("user", &person(&p.user_name, &p.user_email, style));
}

fn status(p: &Properties, style: &Palette) -> String {
    let mut parts = Vec::new();
    if p.is_bare {
        parts.push(style.bare_style.apply("bare"));
    } else if p.is_dirty {
        let word = if p.changes == "1" { "change" } else { "changes" };
        parts.push(style.dirty_style.apply(&format!("{} uncommitted {word}", p.changes)));
    } else {
        parts.push("clean".to_string());
    }
    match p.unpushed.as_str() {
        "" | "0" => {}
        "1" => parts.push("1 unpushed commit".to_string()),
        count => parts.push(format!("{count} unpushed commits")),
    }
    if !p.repo_state.is_empty() {
        parts.push(style.repo_state.apply(&format!("{} in progress", p.repo_state)));
    }
    if p.is_shallow {
        parts.push(style.repo_state.apply("shallow"));
    }
    parts.join(", ")
}

/// `Ada Lovelace <ada@example.com>`, or what there is of it.
fn person(name: &str, email: &str, style: &Palette) -> String {
    let email = if email.is_empty() { String::new() } else { format!("<{email}>") };
    match (name.is_empty(), email.is_empty()) {
        (true, true) => style.missing.apply(or_missing("")),
        (false, true) => style.author_name.apply(name),
        (true, false) => style.author_email.apply(&email),
        (false, false) => {
            format!("{} {}", style.author_name.apply(name), style.author_email.apply(&email))
        }
    }
}

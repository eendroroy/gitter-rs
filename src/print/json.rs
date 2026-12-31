use crate::repository::properties::Properties;
use serde_json::{Value, json};

/// Stable JSON shape of a repository; absent values are `null`, and addresses have no passwords.
pub fn to_json(p: &Properties) -> Value {
    let p = &p.without_passwords();
    let text = |s: &str| (!s.is_empty()).then(|| s.to_string());
    let count = |s: &str| s.parse::<usize>().ok();

    let commit = json!({
        "hash": text(&p.commit_hash),
        "summary": text(&p.commit_summary),
        "author_name": text(&p.author_name),
        "author_email": text(&p.author_email),
        "time": text(&p.absolute_time),
        "timestamp": p.timestamp,
    });
    let remotes = p
        .remotes
        .iter()
        .map(|r| {
            json!({
                "name": text(&r.name),
                "fetch_url": text(&r.fetch_url),
                "push_url": text(&r.push_url),
            })
        })
        .collect::<Vec<_>>();
    let languages = p
        .languages
        .iter()
        .map(|(name, lines)| {
            json!({
                "name": name,
                "lines_of_code": lines,
            })
        })
        .collect::<Vec<_>>();

    json!({
        "name": p.name,
        "path": p.json_path(),
        "absolute_path": p.repo_path.to_string_lossy(),
        "nesting": p.nesting,
        "bare": p.is_bare,
        "shallow": p.is_shallow,
        "dirty": p.is_dirty,
        "changes": count(&p.changes),
        "state": text(&p.repo_state),
        "branch": p.on_branch.then(|| text(&p.branch)).flatten(),
        "detached": p.is_detached,
        "default_branch": text(&p.default_branch),
        "branch_count": p.branch_count,
        "upstream": text(&p.upstream),
        "ahead": count(&p.ahead),
        "behind": count(&p.behind),
        "fetched_at": p.fetched,
        "upstream_gone": text(&p.upstream_gone),
        "unpushed": count(&p.unpushed),
        "tag": p.has_tag.then_some(&p.tag),
        "release": p.has_release.then_some(&p.release),
        "unreleased": count(&p.unreleased),
        "commit": commit,
        "commit_count": p.commit_count,
        "contributor_count": p.contributor_count,
        "remote": {
            "name": text(&p.remote_name),
            "fetch_url": text(&p.remote_fetch),
            "push_url": text(&p.remote_push),
            "web_url": text(&p.remote_web),
        },
        "remotes": remotes,
        "remote_count": p.remote_count,
        "tag_count": p.tag_count,
        "worktree_of": text(&p.worktree_of),
        "worktree_count": p.worktree_count,
        "stash_count": p.stash_count,
        "labels": p.labels,
        "user_name": text(&p.user_name),
        "user_email": text(&p.user_email),
        "size": text(&p.repo_size),
        "size_bytes": p.size_bytes,
        "language": text(&p.top_lang),
        "languages": languages,
        "lines_of_code": p.lines_of_code(),
    })
}

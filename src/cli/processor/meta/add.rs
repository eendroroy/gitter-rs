use super::clone::{check_target, clone};
use super::{fail, warn, write_or_fail};
use crate::STYLE;
use crate::cli::gitter::{MetaAddArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::meta::{Metadata, normalize_path, same_url, store};
use crate::style::tip;
use std::path::Path;

pub fn add(repo: &RepoArgs, file: &Path, args: &MetaAddArgs) {
    let mut data = store::load_or_default(file).unwrap_or_else(|e| fail(e));

    let url_name = args.url.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or("");
    let name = args
        .name
        .clone()
        .unwrap_or_else(|| url_name.strip_suffix(".git").unwrap_or(url_name).to_string());
    if name.is_empty() {
        fail(format!("the url has no repository name{}", tip("give one with --name")));
    }

    let path = normalize_path(&format!("{}/{}", args.path.to_string_lossy(), name));
    let mut meta = Metadata::new(&path, &args.url, args.branch.clone());
    meta.labels = args.labels.clone();
    meta.labels.sort();
    meta.labels.dedup();
    meta.validate().unwrap_or_else(|e| fail(e));

    if data.repos.iter().any(|r| r.path == meta.path) {
        fail(format!("{} already exists in the metafile", meta.path));
    }
    if let Some(other) = data.repos.iter().find(|r| same_url(&r.url, &meta.url)) {
        warn(format!("{} already records the same url", other.path));
    }

    // Checked up front, so that a refused clone leaves the metafile alone.
    if args.clone {
        check_target(&meta, &repo.directory).unwrap_or_else(|e| fail(e));
    }
    if !args.dry_run {
        data.repos.push(meta.clone());
        write_or_fail(file, &data);
    }

    let marks = if args.clone { &[Mark::Add, Mark::Clone][..] } else { &[Mark::Add] };
    let columns = Columns::of(repo, std::slice::from_ref(&meta));
    let mut report = Report::new(repo, columns, marks, args.dry_run);
    report.repo(Mark::Add, &meta, &STYLE.remote_fetch.apply(&meta.url));
    if args.clone {
        clone(&meta, &repo.directory, true, args.dry_run).unwrap_or_else(|e| fail(e));
        report.repo(Mark::Clone, &meta, "");
    }
    if args.dry_run {
        report.summary("");
    }
}

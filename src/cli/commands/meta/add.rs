use super::clone::{check_target, clone};
use super::{warn, warn_passwords, write};
use crate::STYLE;
use crate::address::{may_hide_password, without_password};
use crate::cli::command_line::{MetaAddArgs, RepoArgs};
use crate::cli::print::{Columns, Mark, Report};
use crate::contract::{Outcome, Stop};
use crate::meta::{MetaFile, Metadata, normalize_path, same_url, store};
use crate::style::{reason, show_controls, tip};
use std::io::Read;
use std::path::Path;

/// In place of an address: reads them from standard input.
const LIST: &str = "-";

pub fn add(repo: &RepoArgs, file: &Path, args: &MetaAddArgs) -> Result<Outcome, Stop> {
    if args.url == LIST {
        return add_list(repo, file, args);
    }
    let mut data = store::load_or_default(file).map_err(Stop::failed)?;
    warn_passwords(&data);

    let url = without_password(&args.url);
    let name = args.name.as_deref().unwrap_or_else(|| name_in(&url));
    if name.is_empty() {
        return Err(Stop::failed(format!("{NO_NAME}{}", tip("give one with --name"))));
    }
    let meta = entry(args, &args.url, name).map_err(Stop::failed)?;
    if data.repos.iter().any(|r| r.path == meta.path) {
        return Err(Stop::failed(already_exists(&meta)));
    }
    same_elsewhere(&data, &meta).into_iter().for_each(warn);
    not_recorded(&args.url, &meta).into_iter().for_each(warn);

    // Checked up front, so that a refused clone leaves the metafile alone.
    if args.clone {
        check_target(&meta, &repo.directory).map_err(Stop::failed)?;
    }
    if !args.dry_run {
        data.repos.push(meta.clone());
        write(file, &data)?;
    }

    let marks = if args.clone { &[Mark::Add, Mark::Clone][..] } else { &[Mark::Add] };
    let columns = Columns::of(repo, std::slice::from_ref(&meta));
    let mut report = Report::new(repo, columns, marks, args.dry_run);
    report.repo(Mark::Add, &meta, &STYLE.remote_fetch.apply(&meta.shown_url()));
    if args.clone {
        // With the password, if there is one: only the metafile must not have it.
        let given = Metadata {
            url: args.url.clone(),
            ..meta.clone()
        };
        clone(&given, &repo.directory, Default::default(), true, args.dry_run)
            .map_err(Stop::failed)?;
        report.repo(Mark::Clone, &meta, "");
    }
    if args.dry_run {
        report.summary("");
    }
    Ok(Outcome::Good)
}

/// Records the repositories of a list on standard input: all of them, or none if a line is wrong.
fn add_list(repo: &RepoArgs, file: &Path, args: &MetaAddArgs) -> Result<Outcome, Stop> {
    if args.name.is_some() {
        let tip = tip("write a path after each address");
        return Err(Stop::refused(format!("--name is for one repository{tip}")));
    }
    if args.clone {
        let tip = tip("run `gitter meta sync` afterwards");
        return Err(Stop::refused(format!("--clone is for one repository{tip}")));
    }
    let mut data = store::load_or_default(file).map_err(Stop::failed)?;
    warn_passwords(&data);
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .map_err(|e| Stop::failed(format!("cannot read standard input: {}", reason(&e))))?;

    let mut added: Vec<Metadata> = Vec::new();
    let mut known = 0;
    let (mut wrong, mut warnings) = (Vec::new(), Vec::new());
    let input = input.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&input);
    for (index, line) in input.split(|byte| *byte == b'\n').enumerate() {
        let line = line.trim_ascii();
        if line.is_empty() || line.starts_with(b"#") {
            continue;
        }
        match read_line(args, line, &data) {
            Ok(Some((meta, warning))) => {
                warnings.extend(same_elsewhere(&data, &meta));
                warnings.extend(warning);
                data.repos.push(meta.clone());
                added.push(meta);
            }
            Ok(None) => known += 1,
            Err(problem) => wrong.push(format!("\n  line {}: {problem}", index + 1)),
        }
    }
    if !wrong.is_empty() {
        let wrong = wrong.concat();
        return Err(Stop::failed(format!("nothing was added, as the list has mistakes{wrong}")));
    }
    warnings.into_iter().for_each(warn);
    // Such as after a command that failed.
    if added.is_empty() && known == 0 {
        let tip = tip("write one address on each line");
        return Err(Stop::failed(format!("the list is empty{tip}")));
    }
    if !args.dry_run && !added.is_empty() {
        write(file, &data)?;
    }

    let mut report = Report::new(repo, Columns::of(repo, &added), &[Mark::Add], args.dry_run);
    for meta in &added {
        report.repo(Mark::Add, meta, &STYLE.remote_fetch.apply(&meta.shown_url()));
    }
    report.count(Mark::Ok, known);
    report.summary("");
    Ok(Outcome::Good)
}

/// The repository of a line and a warning about its address, or `None` if it is recorded already, so
/// that a list can be read again.
fn read_line(
    args: &MetaAddArgs,
    line: &[u8],
    data: &MetaFile,
) -> Result<Option<(Metadata, Option<String>)>, String> {
    let line = std::str::from_utf8(line).map_err(|_| "it is not valid UTF-8")?;
    // The path can have spaces. A tab may separate them, but other control characters could hide
    // something in a terminal.
    let (url, path) = line.split_once([' ', '\t']).unwrap_or((line, ""));
    let path = path.trim();
    if line.chars().any(|c| c.is_control() && c != '\t') || path.contains('\t') {
        return Err("it has control characters".to_string());
    }
    let without = without_password(url);
    let path = if path.is_empty() { name_in(&without) } else { path };
    if path.is_empty() {
        return Err(NO_NAME.to_string());
    }
    let meta = entry(args, url, path)?;
    match data.repos.iter().find(|recorded| recorded.path == meta.path) {
        Some(recorded) if same_url(&recorded.url, &meta.url) => Ok(None),
        Some(recorded) => {
            Err(format!("{}, with {}", already_exists(&meta), show_controls(&recorded.shown_url())))
        }
        None => {
            let warning = not_recorded(url, &meta);
            Ok(Some((meta, warning)))
        }
    }
}

const NO_NAME: &str = "the url has no repository name";

/// The name of the repository in its address, or an empty text.
fn name_in(url: &str) -> &str {
    let name = url.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or("");
    name.strip_suffix(".git").unwrap_or(name)
}

/// The checked entry for a repository at `path` in the directory of `--path`.
fn entry(args: &MetaAddArgs, url: &str, path: &str) -> Result<Metadata, String> {
    if may_hide_password(url) {
        // Without the address, as nobody knows which part of it is the password.
        let tip =
            tip("write %2F for a `/` in a password, and %40 for an `@` in a password or path");
        return Err(format!("the url may have a password that cannot be told from its path{tip}"));
    }
    let path = normalize_path(&format!("{}/{path}", args.path.to_string_lossy()));
    let mut meta = Metadata::new(&path, url, args.branch.clone());
    meta.labels = args.labels.clone();
    meta.labels.sort();
    meta.labels.dedup();
    meta.validate()?;
    Ok(meta)
}

/// A warning if the address that was given has something that the metafile must not have.
fn not_recorded(given: &str, meta: &Metadata) -> Option<String> {
    (given != meta.url).then(|| {
        let tip = tip("Git can remember them for you: see `git help credentials`");
        format!("{} is recorded without the name or password in its address{tip}", meta.path)
    })
}

fn already_exists(meta: &Metadata) -> String {
    format!("{} already exists in the metafile", meta.path)
}

/// A warning if another entry has the same address.
fn same_elsewhere(data: &MetaFile, meta: &Metadata) -> Option<String> {
    let other = data.repos.iter().find(|recorded| same_url(&recorded.url, &meta.url))?;
    Some(format!("{} already records the same url", other.path))
}

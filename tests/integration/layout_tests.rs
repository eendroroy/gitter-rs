//! Which part of the code may use which other: see "Where code belongs" in `docs/code-guide.md`.

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};

/// The parts of `src`, from top to bottom. Each may only use those below it.
const PARTS: [&str; 21] = [
    "flow",
    "cli::commands",
    "cli::execute",
    "cli::find",
    "cli::print",
    "validate",
    "cli::command_line",
    "contract",
    "cli::command_line::args",
    "failed",
    "config",
    "workspace",
    "placeholder",
    "macros",
    "program",
    "repository",
    "meta",
    "crash",
    "replace",
    "address",
    "style",
];

/// What `main.rs` and the macros offer to everybody, by its name right after `crate::`.
const FOR_ALL: [&str; 8] = [
    "STYLE",
    "IGNORE_FILE",
    "META_FILE",
    "print",
    "println",
    "eprintln",
    "print_error",
    "print_warn",
];

/// All files in `src`, by their path in it, without comments and unit tests.
fn sources() -> Vec<(PathBuf, String)> {
    fn read(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read(&path, files);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    read(&src, &mut files);
    files.sort();
    let code = |path: &PathBuf| {
        let text = fs::read_to_string(path).unwrap();
        // Unit tests are at the end of a file.
        let lines = text.lines().take_while(|line| *line != "#[cfg(test)]");
        let lines = lines.filter(|line| !line.trim_start().starts_with("//"));
        lines.collect::<Vec<_>>().join("\n")
    };
    files
        .iter()
        .map(|path| (path.strip_prefix(&src).unwrap().to_path_buf(), code(path)))
        .collect()
}

/// The module of a file, such as `cli::find::fetch`.
fn module(file: &Path) -> String {
    let names = file.with_extension("");
    let names = names.iter().map(|name| name.to_str().unwrap()).filter(|name| *name != "mod");
    names.collect::<Vec<_>>().join("::")
}

/// The place in `PARTS` of the part that a path such as `cli::find::fetch` is in. If one part is in
/// another, the inner one counts.
fn part(path: &str) -> Option<usize> {
    let has = |part: &str| {
        path.strip_prefix(part)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
    };
    (0..PARTS.len())
        .filter(|&index| has(PARTS[index]))
        .max_by_key(|&index| PARTS[index].len())
}

/// The paths in `code` that start with `crate` or `super`, from the root of the crate. Of a list,
/// such as `crate::cli::{find, print}`, each entry counts.
fn used(code: &str, module: &str) -> Vec<String> {
    let path =
        Regex::new(r"\b(crate|(?:super::)*super)::((?:\w+::)*)(?:(\w+)|\{([^}]*)\})").unwrap();
    let mut used = Vec::new();
    for found in path.captures_iter(code) {
        let mut names: Vec<&str> = Vec::new();
        if &found[1] != "crate" {
            names = module.split("::").collect();
            names.truncate(names.len().saturating_sub(found[1].split("::").count()));
        }
        names.extend(found[2].split("::").filter(|name| !name.is_empty()));
        let last = found.get(3).or(found.get(4)).unwrap().as_str();
        for name in last.split(',').map(str::trim).filter(|name| !name.is_empty()) {
            used.push([&names[..], &[name]].concat().join("::"));
        }
    }
    used
}

#[test]
fn each_part_only_uses_those_below_it() {
    let mut problems = Vec::new();
    for (file, code) in sources() {
        let module = module(&file);
        if ["main", "cli"].contains(&module.as_str()) {
            continue; // They only list and connect the parts.
        }
        let Some(own) = part(&module) else {
            problems.push(format!("src/{}: add its module to PARTS", file.display()));
            continue;
        };
        for path in used(&code, &module) {
            let first = path.split("::").next().unwrap_or_default();
            if FOR_ALL.contains(&first) {
                continue;
            }
            match part(&path) {
                Some(other) if other >= own => {}
                Some(other) => problems.push(format!(
                    "src/{}: `{}` must not use `{}`, which is above it",
                    file.display(),
                    PARTS[own],
                    PARTS[other]
                )),
                None => problems.push(format!("src/{}: `{path}` is in no part", file.display())),
            }
        }
    }
    problems.dedup();
    assert!(problems.is_empty(), "wrong direction:\n{}", problems.join("\n"));
}

/// `validate` turns the common options into `Search`, `View` and `HowToRun`. What finds, runs and
/// prints does not know the command line at all.
#[test]
fn only_the_first_stages_know_the_common_options() {
    let common = Regex::new(r"\b(RepoArgs|OutputArgs)\b").unwrap();
    let mut problems = Vec::new();
    for (file, code) in sources() {
        let module = module(&file);
        let is_in = |parts: &[&str]| parts.iter().any(|name| part(&module) == part(name));
        let knows_them =
            is_in(&["validate", "contract", "cli::command_line", "cli::command_line::args"]);
        if !knows_them && let Some(found) = common.find(&code) {
            problems.push(format!("src/{}: {}", file.display(), found.as_str()));
        }
        if is_in(&["cli::find", "cli::execute", "cli::print"]) {
            let paths = used(&code, &module).into_iter();
            let paths = paths.filter(|path| path.starts_with("cli::command_line"));
            problems.extend(paths.map(|path| format!("src/{}: {path}", file.display())));
        }
    }
    assert!(problems.is_empty(), "use a type of `contract`:\n{}", problems.join("\n"));
}

/// Others only need the names of the shells, which clap_complete has as an enum.
#[test]
fn only_the_command_line_and_the_configuration_use_clap() {
    let clap = Regex::new(r"\bclap(_\w+)?::(\w+)").unwrap();
    let mut problems = Vec::new();
    for (file, code) in sources() {
        if file.starts_with("cli") || file.starts_with("config") {
            continue;
        }
        let found = clap.find_iter(&code).map(|found| found.as_str());
        for name in found.filter(|name| *name != "clap_complete::Shell") {
            problems.push(format!("src/{}: {name}", file.display()));
        }
    }
    assert!(problems.is_empty(), "clap outside `cli` and `config`:\n{}", problems.join("\n"));
}

#[test]
fn paths_are_found_in_each_form() {
    let code = "use crate::style::tip;\nuse super::super::print::{Mark, Report};\n\
                use crate::{\n    eprintln, println,\n};\nlet x = super::fetch::fetch();";
    let expected = [
        "style::tip",
        "cli::print::Mark",
        "cli::print::Report",
        "eprintln",
        "println",
        "cli::find::fetch::fetch",
    ];
    assert_eq!(used(code, "cli::find::find_repos"), expected);
    assert_eq!(part("cli::find::fetch"), part("cli::find"));
    assert_eq!(part("cli::command_line::args::RepoArgs"), part("cli::command_line::args"));
    assert_ne!(part("cli::command_line::args"), part("cli::command_line"));
    assert_eq!(part("metadata"), None);
}

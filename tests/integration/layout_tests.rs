//! Which part of the code may use which other: see "Modules" in `docs/architecture.md`.

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};

/// The parts of `src`, from top to bottom. Each may only use those below it.
const PARTS: [&str; 22] = [
    "flow",
    "commands",
    "find",
    "execute",
    "print",
    "validate",
    "cli",
    "contract",
    "cli::args",
    "failed",
    "config",
    "workspace",
    "placeholder",
    "macros",
    "program",
    "status_line",
    "repository",
    "meta",
    "crash",
    "replace",
    "address",
    "style",
];

/// The steps of the flow. Only `flow` may use them, and none of them uses another. `cli::args` is not
/// one of them, as it has only types.
const STAGES: [&str; 5] = ["cli", "validate", "commands", "find", "execute"];

/// The commands that may use `cli`, as the command line is their topic.
const ABOUT_CLI: [&str; 4] =
    ["commands::completion", "commands::help", "commands::man", "commands::run"];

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

/// The module of a file, such as `find::fetch`.
fn module(file: &Path) -> String {
    let names = file.with_extension("");
    let names = names.iter().map(|name| name.to_str().unwrap()).filter(|name| *name != "mod");
    names.collect::<Vec<_>>().join("::")
}

/// Whether `path` is the module `outer`, or something in it.
fn is_in(path: &str, outer: &str) -> bool {
    path.strip_prefix(outer)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// The place in `PARTS` of the part that a path such as `find::fetch` is in. If one part is in
/// another, the inner one counts.
fn part(path: &str) -> Option<usize> {
    (0..PARTS.len())
        .filter(|&index| is_in(path, PARTS[index]))
        .max_by_key(|&index| PARTS[index].len())
}

/// The paths in `code` that start with `crate` or `super`, from the root of the crate. Of a list,
/// such as `crate::print::{Mark, Report}`, each entry counts.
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

/// `use crate::print` can be for the macro or for the module of the same name. It is for the module
/// if the code has a path that starts with it, or gives it another name.
fn uses_module_print(code: &str) -> bool {
    Regex::new(r"(^|[^:\w])print(::|\s+as\s)|::print\s+as\s")
        .unwrap()
        .is_match(code)
}

/// Why `module` must not use `path`, if it must not.
fn mistake(module: &str, path: &str) -> Option<String> {
    let Some(own) = part(module) else {
        return Some("add its module to PARTS".to_string());
    };
    let Some(other) = part(path) else {
        return Some(format!("`{path}` is in no part"));
    };
    let (own_name, other_name) = (PARTS[own], PARTS[other]);
    let is_stage = |name| STAGES.contains(&name);
    let is_allowed = other_name == "cli" && ABOUT_CLI.iter().any(|about| is_in(module, about));
    if own != other && is_stage(own_name) && is_stage(other_name) && !is_allowed {
        return Some(format!("`{own_name}` must not use `{path}`: both are stages"));
    }
    (other < own).then(|| format!("`{own_name}` must not use `{path}`, which is above it"))
}

#[test]
fn each_part_only_uses_those_below_it_and_no_stage_uses_another() {
    let mut problems = Vec::new();
    for (file, code) in sources() {
        let module = module(&file);
        if module == "main" {
            continue; // It only lists the parts, and calls the flow.
        }
        for path in used(&code, &module) {
            let is_module = path == "print" && uses_module_print(&code);
            if FOR_ALL.contains(&path.as_str()) && !is_module {
                continue;
            }
            if let Some(mistake) = mistake(&module, &path) {
                problems.push(format!("src/{}: {mistake}", file.display()));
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
        let knows_them = is_in(&["validate", "contract", "cli", "cli::args"]);
        if !knows_them && let Some(found) = common.find(&code) {
            problems.push(format!("src/{}: {}", file.display(), found.as_str()));
        }
        if is_in(&["find", "execute", "print"]) {
            let paths = used(&code, &module).into_iter();
            let paths = paths.filter(|path| path.starts_with("cli::"));
            problems.extend(paths.map(|path| format!("src/{}: {path}", file.display())));
        }
    }
    assert!(problems.is_empty(), "use a type of `contract`:\n{}", problems.join("\n"));
}

/// Everything else returns an `Outcome` or a `Stop`. `help` lets clap print its texts and exit.
#[test]
fn only_main_the_command_line_and_the_macros_end_the_program() {
    let mut problems = Vec::new();
    for (file, code) in sources() {
        let module = module(&file);
        let is_in = |parts: &[&str]| parts.iter().any(|part| is_in(&module, part));
        if is_in(&["main", "cli", "macros"]) {
            continue;
        }
        let ends = ends_the_program(&code).into_iter();
        let ends = ends.filter(|end| *end != ".exit()" || !is_in(&["commands::help"]));
        problems.extend(ends.map(|end| format!("src/{}: {end}", file.display())));
    }
    assert!(problems.is_empty(), "return a `Stop`:\n{}", problems.join("\n"));
}

/// Where `code` ends the program by itself, or lets clap do it.
fn ends_the_program(code: &str) -> Vec<&str> {
    let end = r"\bprocess::(exit|abort)\b|\bprocess::\{[^}]*\b(exit|abort)\b|\.exit\(\)";
    Regex::new(end).unwrap().find_iter(code).map(|found| found.as_str()).collect()
}

/// Others only need the names of the shells, which clap_complete has as an enum.
#[test]
fn only_the_command_line_the_commands_and_the_configuration_use_clap() {
    let clap = Regex::new(r"\bclap(_\w+)?::(\w+)").unwrap();
    let mut problems = Vec::new();
    for (file, code) in sources() {
        if ["cli", "commands", "config"].iter().any(|part| file.starts_with(part)) {
            continue;
        }
        let found = clap.find_iter(&code).map(|found| found.as_str());
        for name in found.filter(|name| *name != "clap_complete::Shell") {
            problems.push(format!("src/{}: {name}", file.display()));
        }
    }
    assert!(
        problems.is_empty(),
        "clap outside `cli`, `commands` and `config`:\n{}",
        problems.join("\n")
    );
}

#[test]
fn a_stage_may_not_use_another() {
    for (module, path, is_wrong) in [
        ("commands::git", "find::find_repos", true),
        ("commands::git", "execute::run_per_repo", true),
        ("commands::git", "cli::command", true),
        ("commands::git", "flow::run", true),
        ("find::fetch", "execute::run_per_repo", true),
        ("validate", "cli::receive", true),
        ("workspace::sort", "print::Mark", true),
        ("commands::git", "cli::args::GitArgs", false),
        ("commands::help::print_filter_help", "cli::CLAP_STYLE", false),
        ("commands::script::raw", "commands::script::file::find_script", false),
        ("find::fetch", "contract::Fetch", false),
        ("flow", "find::find_repos", false),
    ] {
        assert_eq!(mistake(module, path).is_some(), is_wrong, "{module} uses {path}");
    }
}

#[test]
fn each_way_to_end_the_program_is_found() {
    for (code, count) in [
        ("std::process::exit(1)", 1),
        ("use std::process::{self, exit};", 1),
        ("error.exit()", 1),
        ("std::process::abort()", 1),
        ("use std::process::{Command, ExitCode, ExitStatus};", 0),
    ] {
        assert_eq!(ends_the_program(code).len(), count, "{code}");
    }
}

#[test]
fn the_module_print_is_not_taken_for_the_macro() {
    for (code, is_module) in [
        ("use crate::print;\nprint!(\"{x}\");", false),
        ("$crate::print!(\"{x}\");", false),
        ("use crate::print;\nfn f(_: &print::Mark) {}", true),
        ("use crate::print as p;\nfn f(_: &p::Mark) {}", true),
        ("use crate::{\n    print as p, style,\n};", true),
    ] {
        assert_eq!(uses_module_print(code), is_module, "{code}");
    }
}

#[test]
fn paths_are_found_in_each_form() {
    let code = "use crate::style::tip;\nuse super::super::print::{Mark, Report};\n\
                use crate::{\n    eprintln, println,\n};\nlet x = super::fetch::fetch();";
    let expected =
        ["style::tip", "print::Mark", "print::Report", "eprintln", "println", "find::fetch::fetch"];
    assert_eq!(used(code, "find::find_repos"), expected);
    assert_eq!(part("find::fetch"), part("find"));
    assert_eq!(part("cli::args::RepoArgs"), part("cli::args"));
    assert_ne!(part("cli::args"), part("cli"));
    assert_eq!(part("metadata"), None);
}

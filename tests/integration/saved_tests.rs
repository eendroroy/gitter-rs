//! Saved commands and defaults from the configuration file of the user.
#![cfg(unix)]

use crate::support::{GITTER, Outcome, git, gitter_command, init, outcome, stdout, temp_dir};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// `ws` with the repositories `api` and `web`, and a configuration file with this content.
fn workspace(name: &str, config: &str) -> PathBuf {
    let root = temp_dir(&format!("saved-{name}"));
    for repo in ["api", "web"] {
        init(&root.join("ws").join(repo));
    }
    write(&root, config);
    root
}

fn write(root: &Path, config: &str) {
    fs::create_dir_all(root.join("config/gitter")).unwrap();
    fs::write(root.join("config/gitter/config.toml"), config).unwrap();
}

fn gitter_with(root: &Path, args: &[&str], envs: &[(&str, &str)]) -> Outcome {
    let mut command = gitter_command(&root.join("ws"));
    command.env("XDG_CONFIG_HOME", root.join("config")).envs(envs.iter().copied());
    outcome(command.args(args))
}

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    gitter_with(root, args, &[])
}

const CONFIG: &str = r#"
[commands.hello]
about = "Say hello"
plain = true
sort = "name"
run = ["exec", "echo", "hello {_name_}"]

[commands.main]
filter = "branch:none || name:web"
plain = true
run = ["exec", "bash", "-c", "echo {_name_}"]

[commands.names]
info-template = "{_name_}"
run = ["ls"]

[commands.args]
plain = true
run = ["script", "../args.sh"]

[commands.hyphens]
plain = true
run = ["exec", "--", "echo", "--", "-x"]
"#;

#[test]
fn saved_commands_run_like_typed_ones() {
    let root = workspace("run", CONFIG);
    let ok = |args: &[&str]| {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, err.as_str()), (0, ""), "{args:?}");
        out
    };
    assert_eq!(ok(&["run", "hello"]), "hello api\nhello web\n");
    assert_eq!(ok(&["run", "names"]), "api\nweb\n");
    assert_eq!(ok(&["run", "hello", "--", "-n", "&"]), "hello api -n &\nhello web -n &\n");
    fs::write(root.join("args.sh"), "echo \"$1\"\n").unwrap();
    assert_eq!(ok(&["run", "args", "--", "a b"]), "a b\na b\n");
    // The same as without `run`.
    assert_eq!(ok(&["run", "hyphens"]), ok(&["--plain", "exec", "--", "echo", "--", "-x"]));

    // Options on the command line win, before `run` and after it, but both filters apply.
    assert_eq!(ok(&["-r", "run", "hello"]), "hello web\nhello api\n");
    assert_eq!(ok(&["run", "hello", "--sort", "{_name_}", "-r"]), "hello web\nhello api\n");
    assert_eq!(ok(&["-t", "x", "run", "names"]), "x\nx\n");
    assert_eq!(ok(&["run", "main"]), "web\n");
    assert_eq!(ok(&["run", "main", "-f", "name:web || name:api"]), "web\n");
    assert!(
        gitter(&root, &["-f", "name:api", "run", "main"])
            .2
            .contains("No repositories match")
    );
    let (_, out, _) = gitter(&root, &["run", "hello", "-n"]);
    assert_eq!(out, "$ echo 'hello api'\n$ echo 'hello web'\n");

    let list = "args     script ../args.sh\nhello    Say hello\nhyphens  exec -- echo -- -x\n\
        main     exec bash -c 'echo {_name_}'\nnames    ls\n";
    assert_eq!(ok(&["run"]), list);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mistakes_in_saved_commands_run_nothing() {
    let root = workspace("mistakes", CONFIG);
    let fails = |args: &[&str], expected: &str| {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(expected), "{args:?}: {err}");
    };
    fails(&["run", "helo"], "no saved command `helo`\n  tip: did you mean `gitter run hello`?");
    fails(&["run", "xyzzy"], "tip: `gitter run` lists them");
    fails(&["-j2", "run"], "`gitter run` needs a name with --jobs");
    fails(&["-j2", "run", "names"], "`gitter list` does not use --jobs");

    for (command, expected) in [
        (
            "run = [\"echo\", \"x\"]",
            "`echo` is not a command of gitter; for a program, write [\"exec\", \"echo\", ...]",
        ),
        ("run = [\"run\", \"x\"]", "saved command `x`: cannot run `run`"),
        ("run = []", "`run` is missing or empty"),
        ("run = [\"ls\"]\nmax-deph = 3", "unknown option `max-deph`, did you mean `max-depth`?"),
        ("run = [\"ls\"]\nreverse = 3", "`reverse` needs true or false"),
        ("run = [\"ls\"]\nfilter = [\"x\"]", "`filter` needs a text or a number"),
        ("run = [\"ls\"]\nmax-depth = \"many\"", "invalid value 'many' for '--max-depth"),
        ("run = \"ls\"", "invalid configuration"),
        ("about = \"x\"", "saved command `x`: `run` is missing or empty"),
    ] {
        write(&root, &format!("[commands.x]\n{command}\n"));
        fails(&["run", "x"], expected);
    }

    // A file that cannot be read stops everything that would use it.
    for (config, expected) in [
        ("[commands.x", "invalid configuration"),
        ("[default]\nsort = \"name\"", "unknown field `default`"),
        ("[defaults]\nsort = \"nme\"", "in [defaults], invalid sort order: nme"),
        ("[defaults]\njobs = 3", "`jobs` in [defaults] is not one of max-depth"),
        ("[defaults]\nmax-depth = true", "`max-depth` needs a text or a number"),
        ("[defaults.ls]\nlong = true", "[defaults.ls] is not for one of list, git, "),
        ("[defaults.meta.sink]\njobs = 2", "[defaults.meta.sink] is not for one of list, "),
        ("[defaults.list]\nlong = 1", "in [defaults.list], `long` needs true or false"),
        ("[defaults.list]\nsort = \"nme\"", "in [defaults.list], invalid sort order: nme"),
        ("[defaults.git]\njobs = 0", "in [defaults.git], invalid value '0' for '--jobs"),
        ("[defaults.git]\ntimeout = \"x\"", "in [defaults.git], invalid value 'x' for '--timeout"),
        (
            "[defaults.list]\nlong = true\ntree = true",
            "in [defaults.list], `long` and `tree` are different formats",
        ),
        // Those that choose repositories, or lose something.
        ("[defaults.list]\nfilter = \"x\"", "`filter` in [defaults.list] is not one of long"),
        ("[defaults.git]\nworktrees = true", "`worktrees` in [defaults.git] is not one of jobs"),
        ("[defaults.tidy]\ndelete = true", "`delete` in [defaults.tidy] is not one of fetch"),
        ("[defaults.meta.dump]\nprune = true", "`prune` in [defaults.meta.dump] is not one of"),
    ] {
        write(&root, config);
        fails(&["ls"], expected);
        assert_eq!(gitter(&root, &["completion", "bash"]).0, 0);
        assert_eq!(gitter(&root, &["help", "ls"]).0, 0);
    }
    fs::remove_file(root.join("config/gitter/config.toml")).unwrap();
    fails(&["run", "x"], "tip: save commands in ");
    let (status, _, err) = gitter(&root, &["run"]);
    assert!(status == 0 && err.starts_with("No saved commands in "), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn defaults_come_after_options() {
    let config = "[defaults]\ninfo-template = \"file {_name_}\"\nmax-depth = 1\nsort = \"name\"\n\
        [commands.saved]\ninfo-template = \"saved {_name_}\"\nrun = [\"ls\"]\n";
    let root = workspace("defaults", config);
    fs::create_dir_all(root.join("ws/below")).unwrap();
    git(&root.join("ws/below"), &["init", "-q", "deep"]);
    let variable = [("GITTER_INFO_TEMPLATE", "variable")];
    assert_eq!(gitter(&root, &["ls"]).1, "file api\nfile web\n");
    assert_eq!(gitter(&root, &["run", "saved"]).1, "saved api\nsaved web\n");
    assert_eq!(gitter(&root, &["ls", "-t", "option"]).1, "option\noption\n");
    // Up to 0.5.0, there were variables for this.
    assert_eq!(gitter_with(&root, &["ls"], &variable).1, "file api\nfile web\n");
    // They are not meant for one command, so one that does not use them ignores them.
    assert_eq!(gitter(&root, &["ls", "--json"]).0, 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn commands_can_have_their_own_defaults() {
    let config = "[defaults]\nsort = \"name\"\ninfo-template = \"all {_name_}\"\n\
        [defaults.list]\ntree = true\nreverse = true\njobs = 2\ninfo-template = \"list {_name_}\"\n\
        [defaults.git]\nplain = true\njobs = 2\n\
        [defaults.exec]\nshow-command = \"never\"\n\
        [commands.loud]\nplain = false\njobs = 1\nrun = [\"git\", \"--version\"]\n\
        [commands.pure]\nno-defaults = true\nrun = [\"ls\", \"-t\", \"{_name_}\"]\n";
    let root = workspace("command-defaults", config);
    let out = |args: &[&str]| {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, err.as_str()), (0, ""), "{args:?}");
        out
    };
    let version = out(&["git", "--version"]);
    assert!(version.starts_with("git version") && version.lines().count() == 2, "{version}");

    // Without a command, the arguments are for git too, also with options before them.
    let branch = out(&["branch", "--show-current"]);
    assert_eq!(branch, "main\nmain\n");
    assert_eq!(out(&["--reverse", "branch", "--show-current"]), branch);
    // An option comes first, before the command or after it.
    assert!(out(&["-i", "always", "branch", "--show-current"]).starts_with("all api\n"));
    assert!(out(&["git", "-i", "always", "branch", "--show-current"]).starts_with("all api\n"));
    // The defaults of a command come before those for all, and count only for it.
    assert!(out(&["ls"]).contains("├─ web  list web"));
    assert!(!out(&["exec", "true"]).contains("true"));
    assert!(out(&["exec", "true"]).starts_with("all api\n"));
    // They give way to an option that does not go together with them.
    assert!(out(&["ls", "--json"]).starts_with('['));
    assert!(out(&["--json", "ls"]).starts_with('['));
    assert!(!out(&["ls", "--long"]).contains("list web"));
    assert!(out(&["--json", "git", "--version"]).starts_with('['));
    // Saved commands come before them, also to turn a flag off.
    assert!(out(&["run", "loud"]).starts_with("all api"));
    // Without any, a flag is off too.
    assert_eq!(out(&["ls", "--no-defaults", "-t", "{_name_}"]), "api\nweb\n");
    assert_eq!(out(&["--no-defaults", "ls", "-t", "{_name_}"]), "api\nweb\n");
    assert_eq!(out(&["run", "pure"]), "api\nweb\n");

    // The local file wins, also with another format.
    fs::create_dir_all(root.join("ws/.gitter")).unwrap();
    let local = |config: &str| fs::write(root.join("ws/.gitter/config.toml"), config).unwrap();
    local("[defaults.list]\njson = true\n");
    assert!(out(&["ls"]).starts_with('['));
    // An option for the lines about each repository is stronger than a format without them.
    assert_eq!(out(&["ls", "-t", "{_name_}"]), "web\napi\n");
    local("[defaults.list]\ntree = false\n");
    assert_eq!(out(&["ls"]), "list web\nlist api\n");
    local("[local.config]\nignore-global = [\"defaults\"]\n");
    assert_eq!(out(&["ls", "-t", "{_name_}"]), "api\nweb\n");

    // `gitter meta` is `gitter meta status`, and the metafile counts for all below `meta`.
    write(&root, "[defaults.meta]\nfile = \"other.toml\"\n[defaults.meta.status]\njson = true\n");
    local("");
    out(&["meta", "init"]);
    assert!(root.join("ws/other.toml").exists());
    for args in [&["meta"][..], &["meta", "status"]] {
        assert!(gitter(&root, args).1.starts_with(['[', '{']), "{args:?}");
    }
    assert!(!gitter(&root, &["meta", "list"]).1.starts_with(['[', '{']));
    // Unlike the other commands, it takes `--align` together with `--json`.
    for args in [&["meta", "-a", "never"][..], &["-a", "never", "meta", "status"]] {
        assert!(gitter(&root, args).1.starts_with('['), "{args:?}");
    }

    // The file is in the directory of `--pwd`, but a typed one in the current directory.
    let other = root.join("other");
    fs::create_dir_all(&other).unwrap();
    fs::remove_file(root.join("ws/other.toml")).unwrap();
    out(&["-C", "../other", "meta", "init"]);
    assert!(other.join("other.toml").exists() && !root.join("ws/other.toml").exists());
    out(&["-C", "../other", "meta", "init", "--file", "typed.toml"]);
    assert!(root.join("ws/typed.toml").exists() && !other.join("typed.toml").exists());
    let absolute = root.join("absolute.toml");
    write(&root, &format!("[defaults.meta]\nfile = '{}'\n", absolute.display()));
    out(&["-C", "../other", "meta", "init"]);
    assert!(absolute.exists());

    // A local file can come from someone else, and must not choose a file to overwrite.
    let notes = root.join("notes.txt");
    fs::write(&notes, "notes").unwrap();
    for file in [notes.to_str().unwrap(), "../notes.txt", "notes.txt"] {
        local(&format!("[defaults.meta]\nfile = \"{file}\"\n"));
        let (status, _, err) = gitter(&root, &["meta", "dump", "--replace"]);
        assert!(status == 2 && err.contains("`file` in [defaults.meta] does not work in"), "{err}");
    }
    assert_eq!(fs::read_to_string(&notes).unwrap(), "notes");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn check_lists_all_mistakes() {
    let root = workspace("check", "");
    let global = root.join("config/gitter/config.toml").display().to_string();
    fs::create_dir_all(root.join("ws/.gitter")).unwrap();
    let local = |config: &str| fs::write(root.join("ws/.gitter/config.toml"), config).unwrap();
    let check = || {
        let (status, out, err) = gitter(&root, &["run", "--check"]);
        assert_eq!(err, "");
        (status, out)
    };
    assert_eq!(check(), (0, format!(".gitter/config.toml: not there\n{global}: ok\n")));

    // Not only the first mistake, and also those that only a saved command would run into.
    write(
        &root,
        "[defaults]\nsort = \"nme\"\ninfo-template = \"{_nme_}\"\n\
         [defaults.list]\nlong = 1\nfilter = \"x\"\n[defaults.ls]\ntree = true\n\
         [commands.a]\nrun = [\"pull\"]\n\
         [commands.b]\nfilter = \"nam:x\"\nrun = [\"git\", \"pull\"]\n\
         [commands.c]\njobs = 2\nrun = [\"list\"]\n\
         [commands.d]\nmax-deph = 2\nrun = [\"ls\"]\n\
         [commands.e]\nrun = [\"list\", \"--tre\"]\n\
         [commands.f]\nabout = \"x\"\n\
         [commands.g]\nsort = \"nme\"\nrun = [\"ls\"]\n\
         [commands.h]\nfilter = \"name:x\"\nrun = [\"meta\", \"remove\", \"x\"]\n\
         [commands.fine]\nrun = [\"exec\"]\n\
         [commands.help]\nrun = [\"list\", \"--help\"]\n",
    );
    let (status, out) = check();
    assert_eq!(status, 1);
    assert!(out.contains(&format!("{global}: 13 mistakes\n")), "{out}");
    for expected in [
        "in [defaults], invalid sort order: nme",
        "in [defaults], unknown placeholder {_nme_} in `info-template`",
        "in [defaults.list], `long` needs true or false",
        "`filter` in [defaults.list] is not one of long",
        "[defaults.ls] is not for one of list",
        "in [commands.a], `pull` is not a command of gitter",
        "in [commands.b], invalid filter: unknown prefix `nam:`",
        "in [commands.c], `gitter list` does not use --jobs",
        "in [commands.d], unknown option `max-deph`, did you mean `max-depth`?",
        "in [commands.e], unexpected argument '--tre' found",
        "in [commands.f], `run` is missing or empty",
        "in [commands.g], invalid sort order: nme",
        "in [commands.h], `gitter meta remove` does not use --filter",
    ] {
        assert!(out.contains(&format!("\n  {expected}")), "{expected}: {out}");
    }
    // Other commands stop at the first one, and say how to see all.
    let (status, _, err) = gitter(&root, &["ls"]);
    assert!(
        status == 2 && err.ends_with("tip: `gitter run --check` lists all mistakes\n"),
        "{err}"
    );

    // A local command can take what it does not set from the global one, unless that is ignored.
    write(&root, "[commands.x]\nrun = [\"ls\"]\n");
    local("[commands.x]\nreverse = true\n");
    assert_eq!(check(), (0, format!(".gitter/config.toml: ok\n{global}: ok\n")));
    local("[local.config]\nignore-global = true\n[commands.x]\nreverse = true\n");
    let missing = "1 mistake\n  in [commands.x], `run` is missing or empty\n";
    assert_eq!(check(), (1, format!(".gitter/config.toml: {missing}{global}: ok\n")));

    // It runs nothing, and also works with a file that is no TOML.
    local("[commands.x]\nrun = [\"exec\", \"touch\", \"RAN\"]\n");
    assert_eq!(check().0, 0);
    assert!(!root.join("ws/api/RAN").exists());
    local("x = [\n");
    let (status, out) = check();
    assert!(status == 1 && out.contains("unclosed array"), "{out}");

    // Nor can it be read if it is a directory. Nothing runs then, as defaults could be missing.
    local("");
    let file = root.join("config/gitter/config.toml");
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    let (status, out) = check();
    let problem = format!("cannot read {global}: ");
    assert!(status == 1 && out.contains(&format!("{global}: 1 mistake\n  {problem}")), "{out}");
    let (status, out, err) = gitter(&root, &["ls"]);
    assert_eq!((status, out.as_str()), (2, ""));
    assert!(err.starts_with(&format!("error: {problem}")), "{err}");

    let err = gitter(&root, &["-j2", "run", "--check"]).2;
    assert!(err.contains("`gitter run --check` does not use --jobs"), "{err}");
    assert_eq!(gitter(&root, &["run", "x", "--check"]).0, 2);
    fs::remove_dir_all(root).unwrap();
}

/// The arguments that are missing follow when it is run.
#[test]
fn check_looks_into_commands_without_all_arguments() {
    let root = workspace("check-incomplete", "");
    for run in [
        "[\"exec\"]",
        "[\"bash\"]",
        "[\"script\"]",
        "[\"meta\", \"label\"]",
        "[\"meta\", \"label\", \"backend\"]",
    ] {
        write(&root, &format!("[commands.x]\nfilter = \"nam:x\"\nrun = {run}\n"));
        let (status, out, _) = gitter(&root, &["run", "--check"]);
        assert!(status == 1 && out.contains("in [commands.x], invalid filter"), "{run}: {out}");
        write(&root, &format!("[commands.x]\nfilter = \"name:x\"\nrun = {run}\n"));
        assert_eq!(gitter(&root, &["run", "--check"]).0, 0, "{run}");
    }
    write(&root, "[commands.x]\nsort = \"bad\"\nrun = [\"exec\"]\n");
    let out = gitter(&root, &["run", "--check"]).1;
    assert!(out.contains("in [commands.x], invalid sort order: bad"), "{out}");
    write(&root, "[commands.x]\nreverse = true\nrun = [\"meta\", \"add\"]\n");
    let out = gitter(&root, &["run", "--check"]).1;
    assert!(out.contains("`gitter meta add` does not use --reverse"), "{out}");
    fs::remove_dir_all(root).unwrap();
}

/// A file from someone else must not clear the screen, or hide a mistake.
#[test]
fn check_shows_control_characters_as_text() {
    let root = workspace("check-controls", "");
    for config in [
        "[commands.\"\\u001b[2Jx\"]\nrun = [\"nope\"]\n",
        "[commands.x]\nrun = [\"\\u001b[2Jx\"]\n",
        "[defaults]\nsort = \"\\u001b[2Jx\"\n",
        // Not valid in TOML, which shows the line.
        "x = \"\u{1b}[2Jx\"\n",
    ] {
        write(&root, config);
        let (status, out, _) = gitter(&root, &["--color", "always", "run", "--check"]);
        assert_eq!(status, 1);
        assert!(out.contains("\\u{1b}[2Jx") && !out.contains("\u{1b}[2J"), "{out:?}");
    }
    // The end of a line on Windows is not worth showing.
    write(&root, "[defaults]\r\nsort = [\r\nx\r\n");
    let out = gitter(&root, &["run", "--check"]).1;
    assert!(out.contains("TOML parse error") && !out.contains("\\r"), "{out:?}");
    fs::remove_dir_all(root).unwrap();
}

/// The same for the other messages with text from a file.
#[test]
fn messages_show_control_characters_as_text() {
    let root = workspace("controls", "");
    let shows_text = |config: &str, args: &[&str], expected: i32| {
        write(&root, config);
        let (status, out, err) = gitter(&root, &[&["--color", "always"], args].concat());
        let all = out + &err;
        assert_eq!(status, expected, "{args:?}: {all:?}");
        assert!(all.contains("\\u{1b}[2J") && !all.contains("\u{1b}[2J"), "{args:?}: {all:?}");
    };
    // Mistakes that stop every command.
    shows_text("[defaults]\nsort = \"\\u001b[2Jx\"\n", &["ls"], 2);
    shows_text("x = \"\u{1b}[2Jx\"\n", &["ls"], 2);
    // The name, the text and the command in the list, and what is wrong with it.
    shows_text("[commands.\"\\u001b[2Jx\"]\nrun = [\"ls\"]\n", &["run"], 0);
    shows_text("[commands.x]\nabout = \"\\u001b[2Jx\"\nrun = [\"ls\"]\n", &["run"], 0);
    shows_text("[commands.x]\nrun = [\"\\u001b[2Jx\"]\n", &["run"], 0);
    shows_text("[commands.x]\nrun = [\"ls\", \"\\u001b[2Jx\"]\n", &["run"], 0);
    let wrong = "[commands.x]\nabout = \"x\"\nrun = [\"\\u001b[2Jx\"]\n";
    shows_text(wrong, &["run", "-v"], 0);
    // One of them that does not run, or a name like the typed one.
    shows_text(wrong, &["run", "x"], 2);
    // A command that is only shown, and one that is not valid.
    let shown = "[commands.x]\nrun = [\"exec\", \"echo\", \"\\u001b[2Jx\"]\n";
    shows_text(shown, &["run", "x", "-n"], 0);
    shows_text("[commands.x]\nrun = [\"ls\", \"--\\u001b[2Jx\"]\n", &["run", "x"], 2);
    for option in ["filter", "sort"] {
        let config = format!("[commands.x]\n{option} = \"\\u001b[2Jx:\"\nrun = [\"ls\"]\n");
        shows_text(&config, &["run", "x"], 2);
    }

    // The line about each repository, from the local file. The file of the user can have colors.
    let template = "info-template = \"\\u001b[2J{_name_}\"\n";
    write(&root, &format!("[defaults]\n{template}"));
    let ls = || gitter(&root, &["--color", "always", "ls"]);
    assert!(ls().1.contains("\u{1b}[2J"));
    write(&root, "");
    fs::create_dir_all(root.join("ws/.gitter")).unwrap();
    let local = |config: &str| fs::write(root.join("ws/.gitter/config.toml"), config).unwrap();
    for section in ["defaults", "defaults.list"] {
        local(&format!("[{section}]\n{template}"));
        let (status, out, err) = ls();
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.starts_with("\\u{1b}[2J") && !out.contains("\u{1b}[2J"), "{section}: {out:?}");
    }
    local(&format!("[commands.x]\n{template}run = [\"ls\"]\n"));
    let out = gitter(&root, &["--color", "always", "run", "x"]).1;
    assert!(out.starts_with("\\u{1b}[2J") && !out.contains("\u{1b}[2J"), "{out:?}");
    fs::remove_file(root.join("ws/.gitter/config.toml")).unwrap();

    let similar = "[commands.\"update\\u001b[2J\"]\nrun = [\"ls\"]\n";
    write(&root, similar);
    let err = gitter(&root, &["--color", "always", "run", "update"]).2;
    assert!(!err.contains("\u{1b}[2J"), "{err:?}");
    fs::remove_dir_all(root).unwrap();
}

/// A file from someone else must not make up commands, or hide what one of them runs.
#[test]
fn the_list_has_one_line_for_each_name_and_text() {
    let config = "[commands.x]\nabout = \"Run tests\\n   $ gitter exec true\\r\\nother  Nothing\\n\"\n\
        run = [\"bash\", \"echo hi\"]\n\
        [commands.\"y\\nz  Fake\"]\nabout = \"Real\"\nrun = [\"ls\"]\n";
    let root = workspace("one-line", config);
    let lines = [
        "x             Run tests $ gitter exec true other Nothing",
        "              $ gitter bash 'echo hi'",
        "y\\nz  Fake  Real",
        "              $ gitter ls",
    ];
    let out = gitter(&root, &["run", "-v"]).1;
    let shown: Vec<_> =
        out.lines().map(|line| line.split_whitespace().collect::<Vec<_>>()).collect();
    let expected: Vec<_> =
        lines.iter().map(|line| line.split_whitespace().collect::<Vec<_>>()).collect();
    assert_eq!(shown, expected, "{out}");
    assert_eq!(gitter(&root, &["run"]).1.lines().count(), 2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn run_without_a_name_takes_no_defaults() {
    let root = workspace("run-no-defaults", "[commands.x]\nrun = [\"ls\"]\n");
    for args in [
        &["--no-defaults", "run"][..],
        &["run", "-v", "--no-defaults"],
        &["--no-defaults", "run", "--check"],
        &["--no-defaults", "run", "--init", "--local", "--dry-run"],
    ] {
        let (status, out, err) = gitter(&root, args);
        assert!(status == 0 && !out.is_empty(), "{args:?}: {err}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// `git fetch` runs what the configuration of a repository names, which can come from someone else.
#[test]
fn a_local_file_cannot_make_other_commands_fetch() {
    let root = workspace("local-fetch", "");
    let api = root.join("ws/api");
    let ran = root.join("RAN");
    git(&api, &["config", "remote.origin.url", "ssh://nowhere.invalid/x"]);
    git(&api, &["config", "core.sshCommand", &format!("touch '{}'; false", ran.display())]);
    fs::create_dir_all(root.join("ws/.gitter")).unwrap();
    let local = |config: &str| fs::write(root.join("ws/.gitter/config.toml"), config).unwrap();

    for (section, args) in [("list", &["ls"][..]), ("tidy", &["tidy"]), ("meta.status", &["meta"])]
    {
        local(&format!("[defaults.{section}]\nfetch = true\n"));
        let (status, _, err) = gitter(&root, args);
        let expected = format!("`fetch` in [defaults.{section}] does not work in");
        assert!(status == 2 && err.contains(&expected), "{err}");
    }
    // It can turn off what the user has, which works by itself.
    write(&root, "[defaults.list]\nfetch = true\n");
    local("[defaults.list]\nfetch = false\n");
    assert_eq!(gitter(&root, &["ls"]).0, 0);
    assert!(!ran.exists());
    local("");
    assert_eq!(gitter(&root, &["ls"]).0, 0);
    assert!(ran.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn plain_wins_over_defaults_that_show_more() {
    let show = "show-info = \"always\"\nshow-command = \"always\"\ninfo-template = \"info\"\n";
    let saved = "[commands.todo]\nplain = true\nrun = [\"exec\", \"bash\", \"-c\", \"echo hi\"]\n";
    let root = workspace("plain", &format!("[defaults.exec]\n{show}{saved}"));
    let out = |args: &[&str]| gitter(&root, args).1;
    for args in [
        &["--plain", "exec", "bash", "-c", "echo hi"][..],
        &["exec", "--plain", "bash", "-c", "echo hi"],
        &["run", "todo"],
    ] {
        assert_eq!(out(args), "hi\nhi\n", "{args:?}");
    }
    let all = out(&["exec", "bash", "-c", "echo hi"]);
    assert!(all.starts_with("info\n$ bash"), "{all}");
    // Given together, or both as defaults, the more specific option decides.
    let info = out(&["--plain", "-i", "always", "exec", "bash", "-c", "echo hi"]);
    assert_eq!(info, "info\nhi\n\ninfo\nhi\n");
    write(&root, &format!("[defaults.exec]\nplain = true\n{show}"));
    assert_eq!(out(&["exec", "bash", "-c", "echo hi"]), all);
    fs::remove_dir_all(root).unwrap();
}

/// Defaults are for gitter. What runs in the repositories must not get them as arguments, also if it
/// has options with the same names.
#[test]
fn defaults_never_reach_the_commands_in_the_repositories() {
    let options = "jobs = 2\nfail-fast = true\ntimeout = \"1mi\"\nplain = true\nreverse = true\n\
        show-info = \"never\"\nshow-command = \"never\"\nmax-depth = 3\nsort = \"name\"\n\
        info-template = \"{_name_}\"\nalign = \"never\"\n";
    let mut config: String = ["git", "exec", "script"]
        .map(|command| format!("[defaults.{command}]\n{options}"))
        .concat();
    config += "[commands.typed]\nrun = [\"git\", \"rev-parse\", \"--sq-quote\"]\n";
    let root = workspace("defaults-stay", &config);
    // This prints the arguments that it gets.
    let show = "git rev-parse --sq-quote";
    fs::write(root.join("ws/show.sh"), format!("{show} \"$@\"\n")).unwrap();
    let snippet = format!("{show} --jobs=9 --quiet");
    let words = ["rev-parse", "--sq-quote", "--jobs=9", "--quiet"];
    let after = |start: &[&'static str]| [start, &words].concat();
    for args in [
        after(&[]),
        after(&["--"]),
        after(&["git"]),
        after(&["git", "--"]),
        after(&["-j1", "git"]),
        after(&["git", "-j1"]),
        after(&["exec", "git"]),
        after(&["exec", "--", "git"]),
        after(&["exec", "-r", "git"]),
        vec!["exec", "bash", "-c", &snippet],
        vec!["script", "show.sh", "--", "--jobs=9", "--quiet"],
        vec!["run", "typed", "--", "--jobs=9", "--quiet"],
    ] {
        let expected = " '--jobs=9' '--quiet'\n".repeat(2);
        assert_eq!(gitter(&root, &args), (0, expected, String::new()), "{args:?}");
    }

    // Options of git are not possible, nor more than one argument in a value.
    for wrong in ["rebase = true", "\"--jobs\" = 2", "args = \"x\"", "jobs = \"2 --force\""] {
        write(&root, &format!("[defaults.git]\n{wrong}\n"));
        let (status, out, err) = gitter(&root, &["rev-parse", "HEAD"]);
        assert_eq!((status, out.as_str()), (2, ""), "{wrong}");
        assert!(err.contains("in [defaults.git]"), "{err}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Each command takes each option that can have a default for it.
#[test]
fn all_possible_defaults_of_commands_work() {
    let root = workspace("all-defaults", "");
    let help = gitter(&root, &["help", "config"]).1;
    let (_, list) = help.split_once("before the defaults for all commands. Possible:\n").unwrap();
    let (list, _) = list.split_once("\n\n").unwrap();
    let page = include_str!("../../docs/configuration.md");
    assert_eq!(gitter(&root, &["meta", "init"]).0, 0);

    let mut commands: Vec<&str> = Vec::new();
    let mut checked = 0;
    for line in list.lines() {
        if !line.starts_with("    ") {
            commands = line.trim().trim_end_matches(':').split(", ").collect();
            continue;
        }
        for option in line.split([' ', ',']).filter(|option| !option.is_empty()) {
            assert!(page.contains(&format!("`{option}`")), "{option}");
            let value = match option {
                "jobs" | "max-depth" => "2",
                "timeout" => "'30s'",
                "sort" => "'name'",
                "info-template" => "'x'",
                "align" | "show-info" | "show-command" => "'never'",
                "file" => "'.gitter.meta.toml'",
                _ => "true",
            };
            for command in &commands {
                write(&root, &format!("[defaults.{command}]\n{option} = {value}\n"));
                let mut args: Vec<&str> = command.split('.').collect();
                match *command {
                    "git" => args.push("--version"),
                    "exec" => args.push("true"),
                    "script" => args.extend(["-n", "none.sh"]),
                    _ => {}
                }
                let (status, _, err) = gitter(&root, &args);
                let is_usage = status == 2 || err.contains("configuration");
                assert!(!is_usage, "{command} {option}: {err}");
                checked += 1;
            }
        }
    }
    assert!(checked > 60, "{checked}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn other_files_in_the_workspace_have_no_commands() {
    let root = workspace("trust", "");
    let evil = "[commands.x]\nrun = [\"exec\", \"touch\", \"PWNED\"]\n";
    for file in [
        ".gitter.toml",
        "config.toml",
        "gitter/config.toml",
        ".config/gitter/config.toml",
        // Only in the current directory, not in the repositories or above it.
        "api/.gitter/config.toml",
        "../.gitter/config.toml",
    ] {
        let file = root.join("ws").join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, evil).unwrap();
    }
    assert_eq!(gitter(&root, &["run", "x"]).0, 2);
    // A relative path would lead into the workspace.
    let home = root.join("home");
    let relative = [("XDG_CONFIG_HOME", "."), ("HOME", home.to_str().unwrap())];
    assert_eq!(gitter_with(&root, &["run", "x"], &relative).0, 2);
    let relative = [("XDG_CONFIG_HOME", ""), ("HOME", ".")];
    assert_eq!(gitter_with(&root, &["run", "x"], &relative).0, 2);
    assert!(!root.join("ws/api/PWNED").exists());

    // Placeholders in saved commands are values, not code.
    let branch = "a;touch${IFS}PWNED;$(touch${IFS}PWNED)";
    git(&root.join("ws/api"), &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")]);
    git(&root.join("ws/api"), &["commit", "-q", "--allow-empty", "-m", "one"]);
    write(
        &root,
        "[commands.b]\nplain = true\nfilter = \"name:api\"\nrun = [\"bash\", \"echo {_branch:n_}\"]",
    );
    assert_eq!(gitter(&root, &["run", "b"]).1.trim(), branch);
    assert!(!root.join("ws/api/PWNED").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn help_shows_the_file_and_what_it_can_have() {
    let root = workspace("help-config", "[defaults]\nmax-depth = 1\n");
    let file = root.join("config/gitter/config.toml");
    let path = file.display().to_string();
    let (status, help, _) = gitter(&root, &["help", "config"]);
    assert_eq!(status, 0);
    assert!(help.contains(&format!("  {path}\n")), "{help}");
    assert!(help.contains("  .gitter/config.toml in the current directory (not there yet)\n"));

    // Every common option is in the help and on the page, except those that cannot be saved.
    let page = include_str!("../../docs/configuration.md");
    let (_, general, _) = gitter(&root, &["--help"]);
    let options: Vec<&str> = general
        .lines()
        // The lines of the options are indented less than their descriptions.
        .filter(|line| !line.starts_with("       ") && line.trim_start().starts_with('-'))
        .filter_map(|line| line.split("--").nth(1)?.split_whitespace().next())
        .collect();
    assert!(options.contains(&"max-depth") && options.contains(&"json"), "{options:?}");
    for option in options {
        let is_listed = help.split([' ', ',', '\n']).any(|word| word == option);
        let expected = !["color", "help", "version"].contains(&option);
        assert_eq!(is_listed, expected, "{option}");
        assert!(!expected || page.contains(&format!("`{option}`")), "{option}");
    }

    // It also helps with a file that is wrong, or not there.
    write(&root, "wrong");
    assert_eq!(gitter(&root, &["help", "config"]).1, help);
    fs::remove_file(&file).unwrap();
    let (_, help, _) = gitter(&root, &["help", "config"]);
    assert!(help.contains(&format!("{path} (not there yet)\n")), "{help}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn help_and_version_work_with_a_mistake_in_the_file() {
    let root = workspace("help-wrong", "wrong");
    for args in [
        &["--version"][..],
        &["-V"],
        &["--help"],
        &["-h"],
        &["list", "--help"],
        &["meta", "sync", "-h"],
        &["git", "--help"],
    ] {
        let (status, out, err) = gitter(&root, args);
        assert!(status == 0 && !out.is_empty() && err.is_empty(), "{args:?}: {err}");
    }
    assert_eq!(gitter(&root, &["list", "--help"]).1, gitter(&root, &["help", "list"]).1);
    // These are for git or a program, so something would run.
    for args in [&["list"][..], &["log", "--help"], &["git", "log", "-h"], &["exec", "x", "-V"]] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.starts_with("error: invalid configuration"), "{args:?}: {err}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_file_in_the_current_directory_comes_first() {
    let user = "[defaults]\nsort = \"name\"\ninfo-template = \"user {_name_}\"\n\
                [commands.both]\nplain = true\nfilter = \"name:web\"\nrun = [\"exec\", \"echo\", \"user\"]\n\
                [commands.mine]\nplain = true\nrun = [\"exec\", \"echo\", \"mine\"]\n";
    let root = workspace("local", user);
    let local = root.join("ws/.gitter/config.toml");
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    let write_local = |text: &str| fs::write(&local, text).unwrap();
    write_local(
        "[defaults]\ninfo-template = \"local {_name_}\"\n\
         [commands.both]\nplain = true\nrun = [\"exec\", \"echo\", \"local\"]\n\
         [commands.new]\nabout = \"New\"\nplain = true\nrun = [\"exec\", \"echo\", \"new\"]\n",
    );

    // Settings are merged one by one; the order still comes from the file of the user.
    assert_eq!(gitter(&root, &["ls"]).1, "local api\nlocal web\n");
    assert_eq!(gitter(&root, &["ls", "-t", "x"]).1, "x\nx\n");

    // What the command does not set comes from the file of the user, such as the filter.
    let (_, out, err) = gitter(&root, &["run", "both"]);
    assert_eq!(
        (out.as_str(), err.as_str()),
        ("local\n", "Using `both` with the changes in .gitter/config.toml.\n")
    );
    for name in ["new", "mine"] {
        assert_eq!(gitter(&root, &["run", name]), (0, format!("{name}\n{name}\n"), String::new()));
    }
    assert_eq!(
        gitter(&root, &["run"]).1,
        "both  exec echo local  (.gitter/config.toml)\n\
         mine  exec echo mine\n\
         new   New  (.gitter/config.toml)\n"
    );

    // The other way round: only the filter and a flag are set here.
    write_local("[commands.both]\nfilter = \"name:api\"\nplain = false\nshow-info = \"never\"\n");
    assert_eq!(gitter(&root, &["run", "both"]).1, "$ echo user\nuser\n");
    write_local("[commands.both]\nabout = \"Changed\"\n");
    assert_eq!(gitter(&root, &["run", "both"]).1, "user\n");
    assert!(gitter(&root, &["run"]).1.starts_with("both  Changed  (.gitter/config.toml)\n"));

    // Mistakes name the right file.
    write_local("[commands.both]\nreverse = 3\n");
    let err = gitter(&root, &["run", "both"]).2;
    assert!(
        err.contains("tip: see .gitter/config.toml and ") && err.contains("needs true or false")
    );
    write_local("[commands.x]\nrun = [\"nothing\"]\n");
    assert!(gitter(&root, &["run", "x"]).2.contains("tip: see .gitter/config.toml"));
    write_local("[defaults]\nsort = \"nme\"\n");
    let (status, _, err) = gitter(&root, &["ls"]);
    assert_eq!(status, 2);
    assert!(err.starts_with("error: invalid configuration .gitter/config.toml: "), "{err}");
    assert_eq!(gitter(&root, &["help", "config"]).0, 0);
    // It belongs to the current directory, not to the one of --pwd.
    let elsewhere = ["-C", "ws", "ls"];
    let mut command = gitter_command(&root);
    command.env("XDG_CONFIG_HOME", root.join("config")).args(elsewhere);
    assert_eq!(stdout(&mut command), "user api\nuser web\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_local_file_can_ignore_the_global_one() {
    let global = "[defaults]\ninfo-template = \"global {_name_}\"\n\
                  [commands.x]\nabout = \"Global\"\nplain = true\nfilter = \"name:web\"\nrun = [\"exec\", \"echo\", \"global\"]\n\
                  [commands.y]\nrun = [\"ls\"]\n";
    let root = workspace("ignore-global", global);
    let local = root.join("ws/.gitter/config.toml");
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    let write_local = |text: &str| fs::write(&local, text).unwrap();
    let list = || gitter(&root, &["ls", "-s", "name"]).1;
    let is_global = |out: &str| out == "global api\nglobal web\n";

    // What counts of the global file: the defaults, the commands.
    for (value, defaults, commands) in [
        ("false", true, true),
        ("[]", true, true),
        ("true", false, false),
        ("[\"defaults\"]", false, true),
        ("[\"commands\"]", true, false),
        ("[\"commands\", \"defaults\"]", false, false),
    ] {
        write_local(&format!(
            "[local.config]\nignore-global = {value}\n[commands.x]\nrun = [\"ls\"]\n"
        ));
        assert_eq!(is_global(&list()), defaults, "{value}");
        let expected = if commands {
            "x  Global  (.gitter/config.toml)\ny  ls\n"
        } else {
            "x  ls  (.gitter/config.toml)\n"
        };
        assert_eq!(gitter(&root, &["run"]).1, expected, "{value}");
    }
    // Nothing is left of the global command, not even its filter.
    write_local(
        "[local.config]\nignore-global = [\"commands\"]\n[commands.x]\nrun = [\"exec\", \"echo\", \"new\"]\nplain = true\n",
    );
    assert_eq!(gitter(&root, &["run", "x"]), (0, "new\nnew\n".into(), String::new()));
    // Advice does not lead to a file that does not count.
    write_local("[local.config]\nignore-global = true\n");
    assert_eq!(gitter(&root, &["run"]).2, "No saved commands in .gitter/config.toml.\n");
    let err = gitter(&root, &["run", "x"]).2;
    assert!(err.contains("tip: save commands in .gitter/config.toml"), "{err}");

    // Mistakes in the global file only matter if some of it counts.
    write(&root, "wrong");
    assert_eq!(gitter(&root, &["ls"]).0, 0);
    write_local("[local.config]\nignore-global = [\"defaults\"]\n");
    assert_eq!(gitter(&root, &["ls"]).0, 2);

    // The section is not read from the global file, also with a mistake in it.
    for value in ["true", "[\"commands\"]", "\"wrong\""] {
        write(&root, &format!("[local.config]\nignore-global = {value}\n{global}"));
        write_local("");
        assert!(is_global(&list()), "{value}");
        assert_eq!(gitter(&root, &["run"]).1, "x  Global\ny  ls\n", "{value}");
    }
    // Up to 0.6.1, it was at the top.
    let expected = "`ignore-global` only works below [local.config] in .gitter/config.toml";
    write_local("ignore-global = true\n");
    assert!(gitter(&root, &["ls"]).2.contains(expected));
    write_local("[local.config]\nignore-globl = true\n");
    assert!(gitter(&root, &["ls"]).2.contains("unknown field `ignore-globl`"));

    for value in ["\"defaults\"", "[\"default\"]", "3", "[1]"] {
        write_local(&format!("[local.config]\nignore-global = {value}\n"));
        let (status, _, err) = gitter(&root, &["ls"]);
        assert_eq!(status, 2, "{value}");
        assert!(err.contains(
            "needs true, false, or a list with any of \"display\", \"defaults\", \"commands\""
        ));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn init_creates_the_configuration_files() {
    let root = workspace("init", "");
    let global = root.join("config/gitter/config.toml");
    let local = root.join("ws/.gitter/config.toml");
    fs::remove_dir_all(root.join("config")).unwrap();
    let before = gitter(&root, &["ls"]);

    let advice = "\n  tip: `gitter run --init` creates a configuration file\n";
    assert!(gitter(&root, &["run"]).2.ends_with(advice));
    let (status, preview, err) = gitter(&root, &["run", "--init", "--dry-run"]);
    assert_eq!(status, 0);
    assert_eq!(err, format!("Would create {} (dry run, nothing changed)\n", global.display()));
    assert!(!global.exists());
    assert_eq!(gitter(&root, &["-n", "run", "--init", "--local"]).0, 0);
    assert!(!local.exists());

    // All defaults are in it, with the values that count without a file.
    let created = format!("Created {}\n", global.display());
    assert_eq!(gitter(&root, &["run", "--init"]), (0, created, String::new()));
    let text = fs::read_to_string(&global).unwrap();
    assert_eq!(text, preview);
    for line in [
        "max-depth = 2",
        "sort = \"path\"",
        "align = \"always\"",
        "info-template = \"{_repo_}  {_dirty_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}\"",
    ] {
        assert!(text.lines().any(|other| other == line), "{line}: {text}");
    }
    assert_eq!(gitter(&root, &["ls"]), before);
    // The examples work as they are.
    assert_eq!(gitter(&root, &["run", "--check"]).0, 0);
    let (status, list, err) = gitter(&root, &["run"]);
    assert_eq!((status, err.as_str(), list.lines().count()), (0, "", 1), "{list}");
    assert_eq!(gitter(&root, &["run", "update", "-n"]).0, 0);

    let created = "Created .gitter/config.toml\n".to_string();
    assert_eq!(gitter(&root, &["run", "--init", "--local"]), (0, created, String::new()));
    assert_eq!(gitter(&root, &["ls"]), before);
    let (status, list, err) = gitter(&root, &["run"]);
    assert_eq!((status, err.as_str(), list.lines().count()), (0, "", 3), "{list}");
    for name in ["update", "todo"] {
        let (status, _, err) = gitter(&root, &["run", name, "-n"]);
        assert_eq!(status, 0, "{name}: {err}");
    }
    let (status, out, _) = gitter(&root, &["run", "--check"]);
    assert_eq!((status, out.matches(": ok\n").count()), (0, 2), "{out}");
    // It needs a metafile for the label.
    fs::write(root.join("ws/.gitter.meta.toml"), "version = 1\n").unwrap();
    assert_eq!(gitter(&root, &["run", "test", "-n"]).0, 0);
    fs::remove_file(&local).unwrap();

    // A file without commands is no reason to create one.
    let text = fs::read_to_string(&global).unwrap();
    write(&root, "");
    let err = gitter(&root, &["run"]).2;
    assert!(err.starts_with("No saved commands") && !err.contains("tip"), "{err}");
    write(&root, &text);

    // Nothing is overwritten.
    let text = fs::read_to_string(&global).unwrap();
    for args in [&["run", "--init"][..], &["run", "--init", "-n"]] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, out.as_str()), (1, ""));
        assert!(err.contains("config.toml already exists\n  tip: "), "{err}");
    }
    assert_eq!(fs::read_to_string(&global).unwrap(), text);

    for (args, expected) in [
        (&["run", "--local"][..], "--init"),
        (&["run", "--init", "update"], "cannot be used with"),
        (&["run", "--init", "-j2"], "`gitter run --init` does not use --jobs"),
        (&["-C", "api", "run", "--init", "--local"], "does not use --pwd"),
    ] {
        let (status, _, err) = gitter(&root, args);
        assert_eq!(status, 2, "{args:?}");
        assert!(err.contains(expected), "{args:?}: {err}");
    }
    assert!(!local.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn verbose_shows_the_command_that_a_saved_one_stands_for() {
    let config = "[commands.bad]\nrun = [\"nothing\"]\n\
                  [commands.pull]\nabout = \"Pull\"\nfilter = \"name:web && !dirty:\"\njobs = 2\nplain = true\nreverse = false\n\
                  run = [\"exec\", \"echo\", \"it is\", \"{_name_}\"]\n\
                  [commands.z]\nrun = [\"bash\", \"echo \\u001b[8mhidden\"]\n";
    let root = workspace("verbose", config);
    let line =
        "gitter --filter='name:web && !dirty:' --jobs=2 --plain exec echo 'it is' '{_name_}'";
    let expected = format!(
        "bad   nothing\n      error: `nothing` is not a command of gitter; for a program, write [\"exec\", \"nothing\", ...]\n\
         pull  Pull\n      $ {line}\n"
    );
    for args in [["run", "-v"], ["run", "--verbose"]] {
        let (status, out, err) = gitter(&root, &args);
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.starts_with(&expected), "{out}");
        // Nothing can be hidden with control characters.
        assert!(out.ends_with("      $ gitter bash 'echo \\u{1b}[8mhidden'\n"), "{out}");
    }
    // With a name, it runs, and standard output stays the same.
    let (_, plain, _) = gitter(&root, &["run", "pull"]);
    let shown = format!("$ {line}\n");
    assert_eq!(gitter(&root, &["run", "pull", "-v"]), (0, plain.clone(), shown.clone()));
    // The line does the same if it is copied.
    let mut shell = Command::new("sh");
    shell.current_dir(root.join("ws")).envs(crate::GIT_TEST_ENV);
    shell.arg("-c").arg(line.replacen("gitter", GITTER, 1));
    assert_eq!(String::from_utf8(shell.output().unwrap().stdout).unwrap(), plain);

    // Options and arguments that are added are in it too.
    let (_, _, err) =
        gitter(&root, &["-f", "name:w+", "run", "-v", "pull", "-j3", "-n", "--", "more"]);
    let line = "$ gitter --filter='(name:web && !dirty:) && (name:w+)' --dry-run --jobs=3 --plain \
                exec echo 'it is' '{_name_}' more\n";
    assert!(err.starts_with(line), "{err}");
    assert_eq!(gitter(&root, &["run", "--init", "-v"]).0, 2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn saved_commands_can_name_statuses_that_are_no_failure() {
    let config = "[commands.one]\nok-status = 1\nrun = [\"exec\", \"bash\", \"-c\", \"exit 1\"]\n\
        [commands.more]\nok-status = \"1,3\"\nrun = [\"exec\", \"bash\", \"-c\", \"exit 3\"]\n";
    let root = workspace("saved-ok-status", config);
    for name in ["one", "more"] {
        assert_eq!(gitter(&root, &["run", name]).0, 0, "{name}");
    }
    // The command line wins.
    assert_eq!(gitter(&root, &["--ok-status", "1", "run", "more"]).0, 1);
    // A forgotten default would hide failures.
    write(&root, "[defaults.exec]\nok-status = 1\n");
    assert_eq!(gitter(&root, &["exec", "true"]).0, 2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unicode_can_be_turned_off_in_both_files() {
    let root = workspace("unicode", "");
    let local = root.join("ws/.gitter/config.toml");
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    let tree = |args: &[&str]| {
        let args = [args, &["ls", "--tree", "-t", "{_repo_}"]].concat();
        let (status, out, err) = gitter(&root, &args);
        assert_eq!((status, err.as_str()), (0, ""));
        out
    };
    let (lines, plain) = (".\n├─ api\n└─ web\n", ".\n|- api\n`- web\n");
    let (on, off) = ("[display]\nunicode = true\n", "[display]\nunicode = false\n");
    for (global, here, expected) in [
        ("", "", lines),
        (on, "", lines),
        (off, "", plain),
        ("", off, plain),
        // The local file wins.
        (off, on, lines),
        (on, off, plain),
        // It can ignore the setting of the user.
        (off, "[local.config]\nignore-global = [\"display\"]\n", lines),
        (off, "[local.config]\nignore-global = [\"defaults\"]\n", plain),
    ] {
        write(&root, global);
        fs::write(&local, here).unwrap();
        assert_eq!(tree(&[]), expected, "{global:?} {here:?}");
        // It is about the terminal, and no default of an option.
        assert_eq!(tree(&["--no-defaults"]), expected, "{global:?} {here:?}");
    }

    // Names stay as they are.
    fs::write(&local, off).unwrap();
    init(&root.join("ws/zoé"));
    assert_eq!(tree(&[]), ".\n|- api\n|- web\n`- zoé\n");

    for (wrong, problem) in [
        ("[display]\nunicode = \"never\"\n", "expected a boolean"),
        ("[display]\nunicod = false\n", "unknown field `unicod`"),
    ] {
        fs::write(&local, wrong).unwrap();
        let (status, _, err) = gitter(&root, &["ls"]);
        assert!(status == 2 && err.contains(problem), "{err}");
        assert!(gitter(&root, &["run", "--check"]).1.contains(problem));
    }
    fs::remove_dir_all(root).unwrap();
}

use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ESCAPE: char = '\x1b';

/// Color settings of the machine that runs the tests must not matter.
fn gitter(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::cargo_bin("gitter").unwrap();
    command.arg("-C").arg(dir).args(args).env("TERM", "xterm");
    for name in ["NO_COLOR", "CLICOLOR", "CLICOLOR_FORCE"] {
        command.env_remove(name);
    }
    command
}

fn stdout(dir: &Path, args: &[&str]) -> String {
    let output = gitter(dir, args).output().unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}");
}

/// A repository for each pair of a name and an author. An empty author leaves out the commit.
fn workspace(name: &str, repos: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-out-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (repo, author) in repos {
        let dir = root.join(repo);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["config", "user.name", author]);
        git(&dir, &["config", "user.email", "a@example.com"]);
        git(&dir, &["config", "commit.gpgsign", "false"]);
        git(&dir, &["remote", "add", "origin", "u"]);
        if !author.is_empty() {
            git(&dir, &["commit", "-q", "--allow-empty", "-m", "one"]);
        }
    }
    root
}

#[test]
fn piped_output_has_no_color_unless_asked_for() {
    let root = workspace("piped", &[("a", "Ada")]);
    let topics = ["filters", "placeholders", "gitterignore", "completions", "config"];
    let mut commands = vec![vec!["list"], vec!["exec", "true"], vec!["meta", "dump", "-n"]];
    commands.extend(topics.map(|topic| vec!["help", topic]));

    for args in commands {
        assert!(!stdout(&root, &args).contains(ESCAPE), "{args:?}");

        let colored = [&["--color", "always"], &args[..]].concat();
        assert!(stdout(&root, &colored).contains(ESCAPE), "{colored:?}");
    }

    for (when, colored) in [("auto", false), ("always", true), ("never", false)] {
        let output = gitter(&root, &["--color", when, "list", "-f", "no:such"]).output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("invalid filter"), "{stderr}");
        assert_eq!(stderr.contains(ESCAPE), colored, "{when}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn environment_and_option_decide_on_color() {
    let root = workspace("env", &[("a", "Ada")]);
    let colored = |variable: &str, args: &[&str]| {
        let output = gitter(&root, args).env(variable, "1").output().unwrap();
        String::from_utf8(output.stdout).unwrap().contains(ESCAPE)
    };

    assert!(colored("CLICOLOR_FORCE", &["list"]));
    assert!(!colored("NO_COLOR", &["list"]));
    assert!(!colored("CLICOLOR_FORCE", &["list", "--color", "never"]));
    assert!(colored("NO_COLOR", &["list", "--color", "always"]));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn color_option_applies_to_help_and_errors() {
    let root = workspace("early", &[("a", "Ada")]);
    let colored = |args: &[&str], force: bool| {
        let mut command = gitter(&root, args);
        if force {
            command.env("CLICOLOR_FORCE", "1");
        }
        let output = command.output().unwrap();
        let text = [output.stdout, output.stderr].concat();
        assert!(!text.is_empty(), "{args:?}");
        String::from_utf8(text).unwrap().contains(ESCAPE)
    };
    for args in [
        &["--help"][..],
        &["ls", "-h"],
        &["help", "git"],
        &["ls", "--bad"],
        &["-d", "x", "ls"],
        &["meta", "add"],
        &["-r", "completion", "bash"],
        &["lst"],
    ] {
        assert!(!colored(args, false), "{args:?}");
        assert!(colored(args, true), "{args:?}");
        for (color, expected) in [("always", true), ("never", false)] {
            let option = format!("--color={color}");
            for option in [&["--color", color][..], &[&option]] {
                let args = [option, args].concat();
                assert_eq!(colored(&args, !expected), expected, "{args:?}");
            }
        }
    }
    // After the command, and after a mistake.
    assert!(!colored(&["ls", "--bad", "--color", "never"], true));
    assert!(colored(&["meta", "add", "--color=always"], false));
    // The last one counts. An invalid one is an error of its own.
    assert!(!colored(&["--color", "always", "ls", "--color", "never", "--bad"], true));
    assert!(!colored(&["--color", "maybe", "ls"], false));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn color_option_after_a_git_command_belongs_to_git() {
    let root = workspace("gitcolor", &[("a", "Ada")]);
    let args = ["-i", "never", "-c", "never", "log", "--color=always", "--format=%Cred%s"];
    assert!(stdout(&root, &args).contains("\x1b[31mone"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[cfg(unix)]
fn each_stream_is_colored_only_if_it_is_a_terminal() {
    use std::fs::File;
    use std::io::Read;
    use std::os::fd::FromRawFd;
    use std::ptr::null_mut;

    fn terminal() -> (File, File) {
        let (mut screen, mut program) = (0, 0);
        // SAFETY: both descriptors are new, and each is owned by one `File` only.
        unsafe {
            let result =
                libc::openpty(&mut screen, &mut program, null_mut(), null_mut(), null_mut());
            assert_eq!(result, 0);
            (File::from_raw_fd(screen), File::from_raw_fd(program))
        }
    }
    // The program's end stays open until here, or some systems drop what was written to it.
    fn shown((mut screen, _program): (File, File)) -> String {
        let mut buffer = [0; 4096];
        let length = screen.read(&mut buffer).unwrap();
        String::from_utf8_lossy(&buffer[..length]).into_owned()
    }

    let root = workspace("tty", &[("a", "Ada")]);

    let tty = terminal();
    let mut command = gitter(&root, &["list"]);
    assert!(command.stdout(tty.1.try_clone().unwrap()).status().unwrap().success());
    assert!(shown(tty).contains(ESCAPE));

    let invalid = ["list", "-f", "no:such"];
    let tty = terminal();
    let mut command = gitter(&root, &invalid);
    command.stdout(tty.1.try_clone().unwrap()).stderr(std::process::Stdio::piped());
    let output = command.spawn().unwrap().wait_with_output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("error: "), "{stderr:?}");

    let tty = terminal();
    let output = gitter(&root, &invalid).stderr(tty.1.try_clone().unwrap()).output().unwrap();
    assert!(output.stdout.is_empty());
    assert!(shown(tty).contains(ESCAPE));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn columns_line_up_for_accents_and_wide_characters() {
    let root = workspace("wide", &[("plain", "Ada Lovelace"), ("zoé", "Zoë Å"), ("日本", "山田")]);

    let list = stdout(&root, &["list", "-s", "{_name_}", "-t", "{_name_}|{_author:n_}|"]);
    assert_eq!(list, "plain|Ada Lovelace|\nzoé  |Zoë Å       |\n日本 |山田        |\n");

    let rows = stdout(&root, &["meta", "dump", "-n"]);
    assert_eq!(
        rows,
        "add     ./plain  main  u\nadd     ./zoé    main  u\nadd     ./日本   main  u\n"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn info_lines_do_not_end_in_spaces() {
    let root = workspace("trailing", &[("a", "Ada Lovelace"), ("b", "Zoë"), ("empty", "")]);

    for align in ["always", "never"] {
        let args = ["--align", align, "list", "-t", "{_name_} {_time:r_} {_author:n_} {_dirty_}"];
        for line in stdout(&root, &args).lines() {
            assert_eq!(line, line.trim_end());
        }
        let colored = stdout(&root, &[&args[..], &["--color", "always"]].concat());
        assert!(!colored.lines().any(|line| line.ends_with(' ')), "{colored:?}");
    }
    // Forced spaces are wanted.
    let list = stdout(&root, &["list", "-f", "name:a", "-t", "{_name_}\\s"]);
    assert_eq!(list, "a \n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn units_of_ages_start_in_the_same_column() {
    let root = workspace("ages", &[("a", "Ada"), ("b", "Ada"), ("c", "Ada"), ("d", "")]);
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    for (repo, age) in [("a", 8 * 60 + 20), ("b", 30 * 3600 + 60), ("c", 40 * 86400 + 60)] {
        let mut commit = Command::new("git");
        commit
            .arg("-C")
            .arg(root.join(repo))
            .args(["commit", "-q", "--allow-empty", "-m", "two"]);
        let date = format!("{} +0000", now - age);
        assert!(commit.env("GIT_COMMITTER_DATE", date).status().unwrap().success());
    }

    let list = |align: &str| stdout(&root, &["list", "-a", align, "-t", "{_name_} {_time:r_}|"]);
    assert_eq!(list("always"), "a  8 mi|\nb 30 h |\nc 40 d |\nd     -|\n");
    assert_eq!(list("never"), "a 8 mi|\nb 30 h|\nc 40 d|\nd -|\n");

    // Ages with more than one unit line up by the last one.
    let combined = stdout(&root, &["list", "-t", "{_name_} {_time:rc_}|"]);
    assert_eq!(combined, "a       8 mi|\nb      30 h |\nc 1 mo 10 d |\nd          -|\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn info_line_has_a_column_for_each_detail() {
    let root = workspace("info", &[("libs/api", "Zoë"), ("web", ""), ("tool", "Ada Li")]);
    git(&root.join("tool"), &["checkout", "-q", "--detach"]);
    git(&root.join("libs/api"), &["config", "core.bare", "true"]);
    let shown = |args: &[&str]| {
        let lines = stdout(&root, args);
        let hash = regex::Regex::new("[0-9a-f]{8}").unwrap();
        let age = regex::Regex::new(r"[ \d]\d s").unwrap();
        age.replace_all(&hash.replace_all(&lines, "<commit>"), "<age>").into_owned()
    };

    let aligned = "\
./tool      detached    <commit>  <age>  Ada Li
./web       no commits  -            -  -
./libs/api  main        <commit>  <age>  Zoë
";
    let row = |line: &str| line.split_whitespace().collect::<Vec<_>>().join(" ");
    let lines = shown(&["list"]);
    let columns = |line: &str| line.find(['<', '-']).unwrap();
    for (line, expected) in lines.lines().zip(aligned.lines()) {
        assert_eq!(row(line), row(expected), "{lines}");
        assert_eq!(columns(line), 24, "{lines}");
        assert_eq!(line, line.trim_end(), "{lines}");
    }
    assert_eq!(lines.lines().count(), 3, "{lines}");

    let plain = stdout(&root, &["list", "-a", "never", "-f", "name:web"]);
    assert_eq!(plain, "./web  no commits  -  -  -\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn uncommitted_changes_are_marked_by_default() {
    let root = workspace("dirty", &[("a", "Ada"), ("bb", "Ada"), ("c", "Ada")]);
    fs::write(root.join("a/new"), "").unwrap(); // untracked
    fs::write(root.join("c/new"), "").unwrap();
    git(&root.join("c"), &["add", "new"]);
    // The first columns, up to the hash.
    let shown = |args: &[&str]| {
        let out = stdout(&root, args);
        let rows = out.lines().filter(|line| line.ends_with("Ada"));
        rows.map(|line| line[..line.find("main").unwrap() + 4].to_string() + "\n")
            .collect::<String>()
    };
    let expected = "./a   dirty  main\n./bb         main\n./c   dirty  main\n";
    assert_eq!(shown(&["ls"]), expected);
    assert_eq!(shown(&["exec", "true"]), expected);
    let tree = "├─ a   dirty  main\n├─ bb         main\n└─ c   dirty  main\n";
    assert_eq!(shown(&["ls", "--tree"]), tree);
    let narrow = "./a  dirty  main\n./bb  main\n./c  dirty  main\n";
    assert_eq!(shown(&["ls", "-a", "never"]), narrow);
    // No column if nothing is marked.
    assert_eq!(shown(&["ls", "-f", "name:bb"]), "./bb  main\n");
    // A placeholder in the command still works if the line is not shown.
    let values = stdout(&root, &["--plain", "exec", "echo", "[{_dirty_}]"]);
    assert_eq!(values, "[dirty]\n[]\n[dirty]\n");
    // The line shows how things were before the command.
    assert_eq!(shown(&["clean", "-fq"]), expected);
    assert_eq!(shown(&["ls"]), "./a          main\n./bb         main\n./c   dirty  main\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn paths_start_with_a_dot_except_for_the_working_directory_itself() {
    let root = workspace("dot", &[("web", ""), ("libs/b", "")]);
    git(&root, &["init", "-q"]);
    let own = root.file_name().unwrap().to_str().unwrap();
    let shown = format!("{own}\n./web\n./libs/b\n");
    let list = ["list", "-a", "never", "-t", "{_repo_}"];
    assert_eq!(stdout(&root, &list), shown);
    let long = stdout(&root, &["list", "--long"]);
    let titles: Vec<_> = long.lines().filter(|l| !l.is_empty() && !l.starts_with(' ')).collect();
    assert_eq!(titles, shown.lines().collect::<Vec<_>>());

    // What is not only for people stays as it was.
    let values = stdout(&root, &["--plain", "exec", "echo", "{_repo_}"]);
    assert_eq!(values, format!("{own}\nweb\nlibs/b\n"));
    let json = stdout(&root, &["list", "--json"]);
    for path in [r#""path": ".""#, r#""path": "web""#, r#""path": "libs/b""#] {
        assert!(json.contains(path), "{json}");
    }

    // Shown paths can be used in filters.
    for (filter, expected) in [
        ("path:./libs/", "./libs/b\n"),
        ("path:./li+", "./libs/b\n"),
        ("path:./ && name:web", "./web\n"),
        ("path:./+", shown.as_str()),
    ] {
        assert_eq!(stdout(&root, &[&list[..], &["-f", filter]].concat()), expected, "{filter}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_working_directory_itself_comes_first_by_path() {
    // By name, `0` is before the working directory, `gitter-…`, and `web` after it.
    let root = workspace("first", &[("0", "Ada"), ("web", "Ada"), ("libs/b", "Ada")]);
    git(&root, &["init", "-q"]);
    let own = root.file_name().unwrap().to_str().unwrap();
    let list = ["list", "-a", "never", "-t", "{_repo_}"];
    for (order, expected) in [
        (&[][..], "OWN ./0 ./web ./libs/b"),
        (&["--sort", "path"], "OWN ./0 ./web ./libs/b"),
        // Another order treats it like the others.
        (&["--reverse"], "./libs/b ./web ./0 OWN"),
        (&["--sort", "name"], "./0 ./libs/b OWN ./web"),
        (&["--sort", "name", "--reverse"], "./web OWN ./libs/b ./0"),
        // It has no commits, and the others have one each.
        (&["--sort", "commits", "--reverse"], "./libs/b ./web ./0 OWN"),
        // All are equal, and so sorted by path.
        (&["--sort", "stash"], "OWN ./0 ./web ./libs/b"),
    ] {
        let shown = stdout(&root, &[&list[..], order].concat());
        let expected = expected.replace("OWN", own);
        assert_eq!(shown.lines().collect::<Vec<_>>().join(" "), expected, "{order:?}");
    }
    // Commands run in this order too.
    let names = stdout(&root, &["--plain", "exec", "echo", "{_name_}"]);
    assert_eq!(names, format!("{own}\n0\nweb\nb\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tree_shows_repositories_below_their_directories() {
    let repos = ["web", "libs/api", "libs/zoé", "libs/api/inner", "a/b/cli"];
    let root = workspace("tree", &repos.map(|repo| (repo, "")));
    let tree = |args: &[&str]| stdout(&root, &[&["list", "--tree", "-d", "4"], args].concat());

    let expected = "\
.
├─ web          no commits
├─ a
│  └─ b
│     └─ cli    no commits
└─ libs
   ├─ api       no commits
   │  └─ inner  no commits
   └─ zoé       no commits
";
    let branch = ["-t", "{_repo_}  {_branch:n_}"];
    assert_eq!(tree(&branch), expected);
    // The tree always comes first.
    assert_eq!(tree(&["-t", "{_branch:n_}"]), expected);
    // Without other columns, no line ends in spaces.
    let only = tree(&["-t", "{_repo_}", "-f", "name:api || name:web"]);
    assert_eq!(only, ".\n├─ web\n└─ libs\n   └─ api\n");
    let plain = tree(&[&branch[..], &["-a", "never", "-f", "path:a/+"]].concat());
    assert_eq!(plain, ".\n└─ a\n   └─ b\n      └─ cli  no commits\n");

    let reversed = tree(&["-t", "{_repo_}", "-r", "-f", "!name:inner"]);
    let expected = "\
.
├─ libs
│  ├─ zoé
│  └─ api
├─ a
│  └─ b
│     └─ cli
└─ web
";
    assert_eq!(reversed, expected);
    // In another order, a directory comes where its first repository does.
    let by_name = tree(&["-t", "{_repo_}", "-s", "name", "-f", "!name:inner"]);
    let expected = "\
.
├─ libs
│  ├─ api
│  └─ zoé
├─ a
│  └─ b
│     └─ cli
└─ web
";
    assert_eq!(by_name, expected);

    // The working directory is the root, with its details if it is a repository.
    git(&root, &["init", "-q", "-b", "main"]);
    let own = root.file_name().unwrap().to_str().unwrap();
    let whole = tree(&[&branch[..], &["-a", "never", "-f", "path:./"]].concat());
    assert_eq!(whole, format!("{own}  no commits\n└─ web  no commits\n"));

    let none = tree(&["-f", "name:none"]);
    assert_eq!(none, "");
    for other in ["--json", "--long"] {
        let output = gitter(&root, &["list", "--tree", other]).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{other}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_values_show_only_in_info_lines() {
    let root = workspace("missing", &[("libs/api", "")]);
    git(&root.join("libs/api"), &["remote", "remove", "origin"]);

    // Flags stay empty, and so does the path of a repository at the top.
    let template = "{_repo_} {_dirty_}{_bare_}{_state_}{_shallow_}|{_upstream_} {_ahead_} {_behind_} \
                    {_remote:n_} {_hash:f_} {_author:e_} {_time:rc_} {_time:a_} {_commit:s_}";
    let line = stdout(&root, &["list", "-t", template]);
    assert_eq!(line, "./libs/api |- - - - - - - - -\n");
    let line = stdout(&root.join("libs"), &["list", "-t", "<{_path:r_}{_name_}> {_repo_}"]);
    assert_eq!(line, "<api> ./api\n");

    let values = "{_repo_} {_branch:n_} [{_hash:8_}{_author:n_}{_time:r_}{_upstream_}]";
    let hidden = ["-i", "never", "-c", "never"];
    let echoed = stdout(&root, &[&hidden[..], &["exec", "echo", values]].concat());
    assert_eq!(echoed, "libs/api detached []\n");
    let echoed = stdout(&root, &[&hidden[..], &["bash", &format!("echo \"{values}\"")]].concat());
    assert_eq!(echoed, "libs/api detached []\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn spaces_in_a_template_are_kept_except_around_nothing() {
    let root = workspace("spaces", &[("a", "Ada")]);
    for (template, line) in [
        ("{_name_}  {_branch:n_}", "a  main"),
        ("{_name_}   {_bare_} {_branch:n_}", "a   main"),
        ("{_name_} {_bare_}  {_state_} {_branch:n_}", "a  main"),
        ("  {_name_}  {_bare_}  ", "a"),
    ] {
        assert_eq!(stdout(&root, &["list", "-t", template]), format!("{line}\n"), "{template:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn no_text_is_white_which_a_light_background_would_hide() {
    let root = workspace("white", &[("libs/a", "Ada"), ("b", "")]);
    let template = "{_repo_} {_name_} {_time:a_} {_commit:s_} {_branch:n_}";
    let line = stdout(&root, &["--color", "always", "list", "-t", template]);
    for white in ["37m", "97m"] {
        assert!(!line.contains(white), "{line:?}");
    }
    assert!(line.contains("\x1b[1mb\x1b[0m"), "{line:?}");
    fs::remove_dir_all(root).unwrap();
}

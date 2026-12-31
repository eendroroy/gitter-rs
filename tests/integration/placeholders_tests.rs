use crate::support::{gitter_command, stdout};
use std::path::Path;

#[test]
fn script_prints_all_repository_placeholders() {
    gitter_test!(
        args: {
            "script",
            "--filter", "name:repo_bare_06",
            "--placeholder",
            "./tests/scripts/print_placeholders.sh",
        }
        stdout: {
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*/tests/scripts/print_placeholders.sh # with placeholders filled in",
            r"\{ _remote:n_ \}   -- origin",
            r"\{ _remote:f_ \}   -- .*/\.local/repo_06",
            r"\{ _remote:p_ \}   -- .*/\.local/repo_06",
            r"\{ _remote:w_ \}   -- $",
            r"\{ _repo_ \}       -- .local/repo_bare_06",
            r"\{ _name_ \}       -- repo_bare_06",
            r"\{ _path:r_ \}     -- .local/",
            r"\{ _path:a_ \}     -- .*/\.local/",
            r"\{ _nesting_ \}    -- 1",
            r"\{ _branch:n_ \}   -- detached",
            r"\{ _default_ \}    -- $",
            r"\{ _branch:c_ \}   -- 1",
            r"\{ _hash:f_ \}     -- [0-9a-f]{40}",
            r"\{ _hash:8_ \}     -- [0-9a-f]{8}",
            r"\{ _hash:80_ \}    -- [0-9a-f]{40}",
            r"\{ _commit:c_ \}   -- 1",
            r"\{ _author:e_ \}   -- .*",
            r"\{ _author:n_ \}   -- .*",
            r"\{ _time:r_ \}     -- 7 d",
            r"\{ _time:rc_ \}    -- 7 d",
            r"\{ _time:a_ \}     -- \d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}",
            r"\{ _dirty_ \}      --",
            r"\{ _changes_ \}    -- $",
            r"\{ _bare_ \}       -- bare",
            r"\{ _size_ \}       -- \d+K\s*",
            r"\{ _language_ \}   --",
            r"\{ _labels_ \}     -- $",
            r"\{ _worktree_ \}   -- $",
            r"\{ _upstream_ \}   --",
            r"\{ _ahead_ \}      --",
            r"\{ _behind_ \}     --",
            r"\{ _fetched:r_ \}  -- $",
            r"\{ _unpushed_ \}   -- $",
            r"\{ _tag:n_ \}      -- untagged$",
            r"\{ _release_ \}    -- untagged$",
            r"\{ _unreleased_ \} -- $",
            r"\{ _state_ \}      --",
            r"\{ _shallow_ \}    --",
            r"\{ _remote:c_ \}   -- 1",
            r"\{ _tag:c_ \}      -- 0",
            r"\{ _worktree:c_ \} -- 0",
            r"\{ _stash:c_ \}    -- 0",
            r"\{ _user:n_ \}     -- indrajit$",
            r"\{ _user:e_ \}     -- indrajit@example\.com$",
            r"\{ _commit:s_ \}   -- .+",
        }
        stderr: { }
    );
}

/// So that the test above does not forget a new one.
#[test]
fn the_script_has_every_placeholder() {
    let script = include_str!("../scripts/print_placeholders.sh");
    let help = stdout(gitter_command(Path::new(".")).args(["help", "placeholders"]));
    let tags = help.lines().filter_map(|line| line.split_whitespace().next());
    let tags: Vec<_> = tags.filter(|tag| tag.starts_with("{_")).collect();
    assert!(tags.contains(&"{_repo_}"), "{help}");
    for tag in tags {
        let tag = tag.replace("<n>", "8");
        assert!(script.contains(&tag), "{tag} is missing in print_placeholders.sh");
    }
}

#[test]
fn list_renders_all_repository_placeholders() {
    gitter_test!(
        args: {
            "list",
            "--filter", "name:repo_bare_06",
            "--info-template",
            "____{_remote:n_}____{_remote:f_}____{_remote:p_}____{_name_}\
            ____{_path:r_}____{_path:a_}____{_nesting_}____{_branch:n_}\
            ____{_branch:c_}____{_hash:f_}____{_hash:8_}____{_hash:80_}____\
            {_commit:c_}____{_author:e_}____{_author:n_}____{_time:r_}____\
            {_time:a_}____{_dirty_}____{_bare_}____{_size_}____{_language_}____",
        }
        stdout: {
            concat!(
                r"^____origin____.*/\.local/repo_06____.*/\.local/repo_06____",
                r"repo_bare_06____\.local/____.*/\.local/____1____detached",
                r"____1____[0-9a-f]{40}____[0-9a-f]{8}____[0-9a-f]{40}____1____",
                r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}____",
                r"indrajit____7 d____\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}",
                r"________bare____\d+K____-____$"
            ),
        }
        stderr: { }
    );
}

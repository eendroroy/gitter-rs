/// Groups of repository properties that are expensive enough to compute only on demand.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Needed(u32);

impl Needed {
    pub const NONE: Needed = Needed(0);
    pub const REMOTE: Needed = Needed(1);
    pub const BRANCH: Needed = Needed(1 << 1);
    pub const BRANCH_COUNT: Needed = Needed(1 << 2);
    pub const COMMIT: Needed = Needed(1 << 3);
    pub const COMMIT_COUNT: Needed = Needed(1 << 4);
    pub const DIRTY: Needed = Needed(1 << 5);
    pub const SIZE: Needed = Needed(1 << 6);
    pub const LANGUAGE: Needed = Needed(1 << 7);
    pub const TRACKING: Needed = Needed(1 << 8);
    pub const STATE: Needed = Needed(1 << 9);
    pub const COUNTS: Needed = Needed(1 << 10);
    pub const USER: Needed = Needed(1 << 11);
    pub const SUMMARY: Needed = Needed(1 << 12);
    pub const CONTRIBUTORS: Needed = Needed(1 << 13);

    pub const UNPUSHED: Needed = Needed(1 << 14);

    /// From the metafile, not from the repository.
    pub const LABELS: Needed = Needed(1 << 15);

    pub const DEFAULT_BRANCH: Needed = Needed(1 << 16);
    pub const RELEASE: Needed = Needed(1 << 17);
    pub const TAGS: Needed = Needed(1 << 18);
    pub const FETCHED: Needed = Needed(1 << 19);

    pub const ALL: Needed = Needed((1 << 20) - 1);

    /// Names that only a filter uses, so that no output has to wait for them.
    pub const LOCAL_BRANCHES: Needed = Needed(1 << 20);

    /// What `git fetch` does not change, so it can be read before. Only add what surely belongs here:
    /// anything else is read after. In a mirror, a fetch can also create or delete the branch that
    /// is checked out, but that is rare.
    const SAME_AFTER_FETCH: Needed = Needed(
        Self::REMOTE.0
            | Self::BRANCH.0
            | Self::DIRTY.0
            | Self::LANGUAGE.0
            | Self::USER.0
            | Self::LABELS.0,
    );

    pub fn can_change_by_fetch(self) -> bool {
        !self.without(Self::SAME_AFTER_FETCH).is_empty()
    }

    pub fn has(self, other: Needed) -> bool {
        self.0 & other.0 != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn without(self, other: Needed) -> Needed {
        Needed(self.0 & !other.0)
    }

    /// Flag for a placeholder tag as captured by the placeholder regex (without `{_` / `_}`).
    pub fn for_tag(tag: &str) -> Needed {
        match tag {
            "remote:n" | "remote:f" | "remote:p" | "remote:w" => Self::REMOTE,
            "branch:n" => Self::BRANCH,
            "default" => Self::DEFAULT_BRANCH,
            "branch:c" => Self::BRANCH_COUNT,
            "hash" | "hash:f" | "author:e" | "author:n" | "time:r" | "time:rc" | "time:a" => {
                Self::COMMIT
            }
            "commit:c" => Self::COMMIT_COUNT,
            "dirty" | "changes" => Self::DIRTY,
            "size" => Self::SIZE,
            "language" => Self::LANGUAGE,
            "upstream" | "ahead" | "behind" => Self::TRACKING,
            "tag:n" => Self::TAGS,
            "release" | "unreleased" => Self::RELEASE,
            "fetched:r" => Self::FETCHED,
            "labels" => Self::LABELS,
            "unpushed" => Self::UNPUSHED,
            "state" | "shallow" => Self::STATE,
            "remote:c" | "tag:c" | "worktree:c" | "stash:c" => Self::COUNTS,
            "user:n" | "user:e" => Self::USER,
            "commit:s" => Self::SUMMARY,
            _ => Self::NONE,
        }
    }
}

impl std::ops::BitOr for Needed {
    type Output = Needed;

    fn bitor(self, rhs: Needed) -> Needed {
        Needed(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Needed {
    fn bitor_assign(&mut self, rhs: Needed) {
        self.0 |= rhs.0;
    }
}

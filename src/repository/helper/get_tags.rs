use git2::{DescribeOptions, Repository};

/// The names of tags. Both are only for filters, but `current` also says what `tag` can be.
#[derive(Default)]
pub struct Tags {
    pub all: Vec<String>,
    /// Those on the current commit.
    pub current: Vec<String>,
    /// The one of these that Git chooses, as `git describe --tags --exact-match` does.
    pub tag: Option<String>,
}

pub fn get_tags(repository: &Repository) -> Tags {
    let head = repository.head().and_then(|head| head.peel_to_commit()).ok();
    let head = head.map(|commit| commit.id());
    let mut tags = Tags::default();
    let references = repository.references_glob("refs/tags/*").into_iter().flatten().flatten();
    for reference in references {
        let Ok(name) = reference.shorthand().map(String::from) else { continue };
        if head.is_some() && reference.peel_to_commit().ok().map(|commit| commit.id()) == head {
            tags.current.push(name.clone());
        }
        tags.all.push(name);
    }
    if !tags.current.is_empty() {
        let options = &mut DescribeOptions::new();
        let found = repository.describe(options.describe_tags().max_candidates_tags(0));
        let found = found.and_then(|describe| describe.format(None)).ok();
        tags.tag = found.or_else(|| tags.current.first().cloned());
    }
    tags
}

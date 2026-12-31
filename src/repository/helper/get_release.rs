use git2::{DescribeFormatOptions, DescribeOptions, Repository};

/// The nearest tag in the history of `HEAD`, as `git describe --tags` finds it, and the number of
/// commits that came after it. `None` if there is no tag.
pub fn get_release(repository: &Repository) -> Option<(String, usize)> {
    // Otherwise the whole history would be read to find none.
    repository.references_glob("refs/tags/*").ok()?.next()?.ok()?;
    let describe = repository.describe(DescribeOptions::new().describe_tags()).ok()?;
    // `v1.4.0-12-gf2e91f8`: the name can have a `-` too.
    let mut format = DescribeFormatOptions::new();
    let text = describe.format(Some(format.always_use_long_format(true))).ok()?;
    let mut parts = text.rsplitn(3, '-').skip(1);
    let commits = parts.next()?.parse().ok()?;
    Some((parts.next()?.to_string(), commits))
}

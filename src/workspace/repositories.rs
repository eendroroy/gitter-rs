use crate::crash::or_crashed;
use crate::repository::needed::Needed;
use crate::repository::properties::Properties;
use crate::repository::property_lengths::PropertyLengths;
use crate::workspace::filter::Filter;
use crate::workspace::sort::sort_key;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

const MAX_CONCURRENT_TASKS: usize = 20;

/// The labels of the metafile, by the path of the repository.
pub type Labels = HashMap<PathBuf, Vec<String>>;

/// A repository that is there, but that could not be read.
#[derive(Debug, Clone)]
pub struct Unreadable {
    /// Only where it is.
    pub props: Properties,
    /// Completes a sentence that starts with its path.
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Repositories {
    pub props: Vec<Properties>,
    /// Without a filter, or if the filter matched before reading failed.
    pub unreadable: Vec<Unreadable>,
    /// Those for which the filter could not be checked.
    pub undecided: Vec<Unreadable>,
    /// Names of those whose age the filter needs, but nobody knows, and why.
    pub without_age: Vec<(String, &'static str)>,
    /// Directories that could not be searched for repositories.
    pub unopened: Vec<PathBuf>,
    pub total: usize, // before filtering
    pub lens: PropertyLengths,
}

/// Runs `work` over `items` on the blocking pool with bounded concurrency; result order is
/// unspecified. `path` tells which repository an item is about.
async fn run_bounded<T, F>(
    items: Vec<T>,
    base_path: &Path,
    path: fn(&T) -> &Path,
    work: F,
) -> (Vec<Properties>, Vec<Unreadable>)
where
    T: Send + 'static,
    F: Fn(T) -> Result<Properties, String> + Send + Sync + 'static,
{
    let work = Arc::new(work);
    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_TASKS));
    let mut tasks = JoinSet::new();
    let mut read = Vec::with_capacity(items.len());

    for item in items {
        let work = Arc::clone(&work);
        let sem = Arc::clone(&semaphore);

        tasks.spawn(async move {
            let _permit = sem.acquire_owned().await.expect("nothing closes the semaphore");
            let repo_path = path(&item).to_path_buf();
            let result = tokio::task::spawn_blocking(move || or_crashed(|| work(item))).await;
            (repo_path, result.expect("a crash of `work` is already an error"))
        });
    }

    let mut unreadable = Vec::new();
    while let Some(result) = tasks.join_next().await {
        match result.expect("nothing in the task panics or cancels it") {
            (_, Ok(props)) => read.push(props),
            (path, Err(reason)) => unreadable.push(Unreadable {
                props: Properties::unread(&path, base_path),
                reason,
            }),
        }
    }
    unreadable.sort_by_cached_key(|failure| (failure.props.nesting, failure.props.repo()));
    (read, unreadable)
}

impl Repositories {
    /// Cheap fields needed by the filter are computed first; the rest (`display`) only for repositories that pass.
    /// `fetch` gets the directories to fetch in: those that pass, if fetching cannot change that, or else all.
    pub async fn new(
        repositories: Vec<PathBuf>,
        path: &Path,
        filter: Option<&Filter>,
        display: Needed,
        labels: Labels,
        fetch: impl Fn(&[PathBuf]),
    ) -> Self {
        let base_path = path.to_owned();
        let first = filter.map_or(display, Filter::needed);
        let filter_first = filter.is_some_and(Filter::before_fetch);
        if !filter_first {
            fetch(&repositories);
        }

        let (mut props, mut unreadable) =
            run_bounded(repositories, path, PathBuf::as_path, move |repo| {
                let mut props = Properties::new(&repo, &base_path, first)?;
                props.labels = labels.get(&repo).cloned().unwrap_or_default();
                Ok(props)
            })
            .await;

        let total = props.len() + unreadable.len();
        let mut undecided = Vec::new();
        let mut without_age = Vec::new();
        if let Some(filter) = filter {
            undecided = std::mem::take(&mut unreadable);
            props.retain(|p| {
                let (matches, unknown_age) = filter.matches(p);
                without_age.extend(unknown_age.map(|reason| (p.name.clone(), reason)));
                matches
            });
            without_age.sort();
        }
        if filter_first {
            fetch(&props.iter().map(|p| p.repo_path.clone()).collect::<Vec<_>>());
        }

        let remaining = display.without(first);
        if !remaining.is_empty() {
            let failed;
            (props, failed) = run_bounded(
                props,
                path,
                |props| &props.repo_path,
                move |mut p| p.extend(remaining).map(|()| p),
            )
            .await;
            unreadable.extend(failed);
        }

        Self {
            props,
            unreadable,
            undecided,
            without_age,
            unopened: Vec::new(),
            total,
            lens: PropertyLengths::default(),
        }
    }

    pub fn sort(&mut self, template: &str, reverse: bool) {
        self.props.sort_by_cached_key(|p| sort_key(template, p));

        if reverse {
            self.props.reverse();
        }
    }

    pub fn compute_lengths(&mut self) {
        self.props.iter().map(Properties::shown).for_each(|props| self.lens.fit(&props));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_crash_is_the_error_of_one_repository() {
        let items = ["/ws/one", "/ws/odd", "/ws/two"].map(PathBuf::from).to_vec();
        let base = Path::new("/ws");
        let (read, unreadable) = run_bounded(items, base, PathBuf::as_path, |path| {
            assert!(!path.ends_with("odd"), "a crash of this test");
            Ok(Properties::unread(&path, Path::new("/ws")))
        })
        .await;
        let mut names: Vec<_> = read.iter().map(|props| props.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["one", "two"]);
        let failed: Vec<_> =
            unreadable.iter().map(|u| (u.props.name.as_str(), u.reason.as_str())).collect();
        assert_eq!(failed, [("odd", "made gitter crash (please report it)")]);
    }
}

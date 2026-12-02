use git2::Repository;

pub fn get_bare(repository: &Repository) -> bool {
    repository.is_bare()
}

use crate::cli::gitter::{BoolChoice, RepoArgs};
use crate::cli::processor::print::info::get_info_line;
use crate::println;
use crate::repository::properties::Properties;
use crate::repository::repositories::Repositories;
use crate::repository::sort::{BY_PATH, check_sort};
use crate::style::{Palette, display_width, one_line, padding};

/// A directory, a repository, or a repository that contains others.
#[derive(Default)]
struct Node<'a> {
    name: &'a str,
    repo: Option<&'a Properties>,
    children: Vec<Node<'a>>,
}

impl<'a> Node<'a> {
    fn add(&mut self, directories: &mut dyn Iterator<Item = &'a str>, repo: &'a Properties) {
        let Some(name) = directories.next() else {
            self.repo = Some(repo);
            return;
        };
        let index =
            self.children.iter().position(|child| child.name == name).unwrap_or_else(|| {
                self.children.push(Node { name, ..Default::default() });
                self.children.len() - 1
            });
        self.children[index].add(directories, repo);
    }

    /// Orders what each directory contains by name, repositories first. By path, a directory would
    /// otherwise come after another one because its repositories are nested deeper.
    fn sort_by_name(&mut self, reverse: bool) {
        self.children.sort_by_key(|child| (child.repo.is_none(), child.name));
        if reverse {
            self.children.reverse();
        }
        self.children.iter_mut().for_each(|child| child.sort_by_name(reverse));
    }

    /// Adds a row for everything below this node: the lines that lead to it, and the node.
    fn rows<'n>(&'n self, lines: &str, rows: &mut Vec<(String, &'n Node<'a>)>) {
        for (index, child) in self.children.iter().enumerate() {
            let last = index + 1 == self.children.len();
            let (branch, below) = if last { ("└─ ", "   ") } else { ("├─ ", "│  ") };
            rows.push((format!("{lines}{branch}"), child));
            child.rows(&format!("{lines}{below}"), rows);
        }
    }
}

/// The repositories below the directories that contain them. The tree takes the place of
/// `{_repo_}` in the info template, and is always the first column. In another order than by path, a
/// directory comes where its first repository does.
pub fn print_tree(repos: &Repositories, args: &RepoArgs, style: &Palette) {
    let mut root = Node {
        name: ".",
        ..Default::default()
    };
    for repo in &repos.props {
        if repo.is_workspace {
            root.name = &repo.name;
            root.repo = Some(repo);
        } else {
            let directories = repo.relative_path.split('/').filter(|part| !part.is_empty());
            root.add(&mut directories.chain([repo.name.as_str()]), repo);
        }
    }
    if check_sort(&args.sort) == Ok(BY_PATH) {
        root.sort_by_name(args.reverse);
    }
    let mut rows = vec![(String::new(), &root)];
    root.rows("", &mut rows);

    let width = |(lines, node): &(String, &Node)| {
        display_width(lines) + display_width(&one_line(node.name))
    };
    let widest = match args.align {
        BoolChoice::Always => rows.iter().filter(|row| row.1.repo.is_some()).map(width).max(),
        BoolChoice::Never => None,
    };
    let template = args.info_template.replace("{_repo_}", "");
    for (lines, node) in &rows {
        let name = one_line(node.name);
        let lines_and = |name: String| format!("{}{name}", style.tree.apply(lines));
        let Some(repo) = node.repo else {
            println!("{}", lines_and(style.path.apply(&name)));
            continue;
        };
        let tree = lines_and(style.name.apply(&name));
        let info = get_info_line(&template, repo, Some(repos.lens), &args.align);
        if info.is_empty() {
            println!("{tree}");
        } else {
            let plain = format!("{lines}{name}");
            println!("{tree}{}  {info}", padding(&plain, widest.unwrap_or(0)));
        }
    }
}

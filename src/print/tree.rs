use super::info::get_info_line;
use crate::contract::{Selection, View};
use crate::println;
use crate::repository::properties::Properties;
use crate::style::{Palette, allows_unicode, display_width, one_line, padding};
use crate::workspace::repositories::Repositories;
use crate::workspace::sort::BY_PATH;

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
    /// `unicode` is whether to draw them with more than ASCII.
    fn rows<'n>(&'n self, lines: &str, unicode: bool, rows: &mut Vec<(String, &'n Node<'a>)>) {
        for (index, child) in self.children.iter().enumerate() {
            let last = index + 1 == self.children.len();
            let (branch, below) = match (last, unicode) {
                (true, true) => ("└─ ", "   "),
                (false, true) => ("├─ ", "│  "),
                (true, false) => ("`- ", "   "),
                (false, false) => ("|- ", "|  "),
            };
            rows.push((format!("{lines}{branch}"), child));
            child.rows(&format!("{lines}{below}"), unicode, rows);
        }
    }
}

/// The repositories below the directories that contain them. The tree takes the place of
/// `{_repo_}` in the info template, and is always the first column. In another order than by path, a
/// directory comes where its first repository does.
pub fn print_tree(repos: &Repositories, view: &View, selection: &Selection, style: &Palette) {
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
    if selection.sort == BY_PATH {
        root.sort_by_name(selection.reverse);
    }
    let mut rows = vec![(String::new(), &root)];
    root.rows("", allows_unicode(), &mut rows);

    let width = |(lines, node): &(String, &Node)| {
        display_width(lines) + display_width(&one_line(node.name))
    };
    let shown = rows.iter().filter(|row| view.align && row.1.repo.is_some());
    let widest = shown.map(width).max().unwrap_or(0);
    let template = view.template.replace("{_repo_}", "");
    for (lines, node) in &rows {
        let name = one_line(node.name);
        let lines_and = |name: String| format!("{}{name}", style.tree.apply(lines));
        let Some(repo) = node.repo else {
            println!("{}", lines_and(style.path.apply(&name)));
            continue;
        };
        let tree = lines_and(style.name.apply(&name));
        let info = get_info_line(&template, repo, repos.lens, view.align);
        if info.is_empty() {
            println!("{tree}");
        } else {
            let plain = format!("{lines}{name}");
            println!("{tree}{}  {info}", padding(&plain, widest));
        }
    }
}

use gpui_kit::*;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
struct FileNode {
    path: PathBuf,
    name: String,
    is_dir: bool,
    children: Vec<FileNode>,
    loaded: bool,
}

impl FileNode {
    fn new_shallow(path: &Path) -> Self {
        let name = path
            .file_name()
            .map(|os_str| os_str.to_string_lossy())
            .unwrap_or_else(|| path.to_string_lossy())
            .to_string();
        let is_dir = path.is_dir();
        Self {
            path: path.to_path_buf(),
            name,
            is_dir,
            children: Vec::new(),
            loaded: !is_dir,
        }
    }

    fn load_children(&mut self) {
        if !self.is_dir || self.loaded {
            return;
        }
        let Ok(entries) = fs::read_dir(&self.path) else {
            self.loaded = true;
            return;
        };

        let mut dirs = Vec::new();
        let mut files = Vec::new();

        for entry in entries.flatten() {
            let child = FileNode::new_shallow(&entry.path());
            if child.is_dir {
                dirs.push(child);
            } else {
                files.push(child);
            }
        }

        dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        dirs.extend(files);
        self.children = dirs;
        self.loaded = true;
    }
}

#[derive(Clone, Debug)]
struct VisibleRow {
    path: PathBuf,
    name: String,
    depth: usize,
    is_dir: bool,
    expanded: bool,
}

pub struct FileTreeView {
    root: FileNode,
    expanded: HashSet<PathBuf>,
    selected: Option<PathBuf>,
    rows: Vec<VisibleRow>,
}

impl FileTreeView {
    pub fn new(root_path: PathBuf) -> Self {
        let mut root = FileNode::new_shallow(&root_path);
        root.is_dir = true;
        root.loaded = false;
        root.load_children();

        let mut expanded = HashSet::new();
        expanded.insert(root.path.clone());

        let mut view = Self {
            root,
            expanded: expanded,
            selected: None,
            rows: Vec::new(),
        };
        view.rebuild_rows();
        view
    }

    fn rebuild_rows(&mut self) {
        self.rows.clear();
        let is_root_expanded = self.expanded.contains(&self.root.path);
        for child in &self.root.children {
            Self::flatten_node(child, 0, &self.expanded, &mut self.rows);
        }
        let _ = is_root_expanded;
    }

    fn flatten_node(
        node: &FileNode,
        depth: usize,
        expanded: &HashSet<PathBuf>,
        out: &mut Vec<VisibleRow>,
    ) {
        let is_expanded = node.is_dir && expanded.contains(&node.path);
        out.push(VisibleRow {
            path: node.path.clone(),
            name: node.name.clone(),
            depth,
            is_dir: node.is_dir,
            expanded: is_expanded,
        });

        if is_expanded {
            for child in &node.children {
                Self::flatten_node(child, depth + 1, expanded, out);
            }
        }
    }

    fn find_and_load_dir(node: &mut FileNode, target: &Path) -> bool {
        if node.path == target {
            node.load_children();
            return true;
        }
        for child in &mut node.children {
            if child.is_dir && Self::find_and_load_dir(child, target) {
                return true;
            }
        }
        false
    }

    fn toggle_dir(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.expanded.contains(path) {
            self.expanded.remove(path);
        } else {
            Self::find_and_load_dir(&mut self.root, path);
            self.expanded.insert(path.to_path_buf());
        }
        self.rebuild_rows();
        cx.notify();
    }

    fn select_file(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.selected = Some(path.to_path_buf());
        cx.notify();
    }
}

impl Render for FileTreeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view_entity = cx.entity().clone();
        let selected_path = self.selected.clone();
        let rows = self.rows.clone();

        div()
            .size_full()
            .bg(rgb(0x1e1f22))
            .text_color(rgb(0xd4d4d4))
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(12.0))
                    .py(px(8.0))
                    .text_xs()
                    .text_color(rgb(0x9da0a6))
                    .border_b_1()
                    .border_color(rgb(0x2b2d30))
                    .child(SharedString::from(self.root.name.clone())),
            )
            .child(
                div().flex_1().child(
                    uniform_list(
                        "file-tree-list",
                        rows.len(),
                        move |visible_range, _window, _cx| {
                            visible_range
                                .map(|idx| {
                                    let row = &rows[idx];
                                    let is_selected = selected_path.as_ref() == Some(&row.path);
                                    let path = row.path.clone();
                                    let is_dir = row.is_dir;
                                    let entity = view_entity.clone();

                                    let prefix = if is_dir {
                                        if row.expanded { "v " } else { "> " }
                                    } else {
                                        "  "
                                    };

                                    let label =
                                        SharedString::from(format!("{}{}", prefix, row.name));

                                    div()
                                        .id(idx)
                                        .h(px(26.0))
                                        .w_full()
                                        .flex()
                                        .items_center()
                                        .pl(px(8.0 + row.depth as f32 * 14.0))
                                        .pr(px(8.0))
                                        .text_sm()
                                        .bg(if is_selected {
                                            rgba(0x373a40ff)
                                        } else {
                                            rgba(0x00000000)
                                        })
                                        .hover(|style| style.bg(rgba(0x2a2d32ff)))
                                        .on_mouse_down(
                                            gpui::MouseButton::Left,
                                            move |_event, _window, cx| {
                                                entity.update(cx, |this, cx| {
                                                    if is_dir {
                                                        this.toggle_dir(&path, cx);
                                                    } else {
                                                        this.select_file(&path, cx);
                                                    }
                                                });
                                            },
                                        )
                                        .child(label)
                                        .into_any_element()
                                })
                                .collect()
                        },
                    )
                    .h_full(),
                ),
            )
    }
}

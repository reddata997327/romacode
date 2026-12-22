//! Display and navigate the diff viewer's file tree.

use std::collections::BTreeSet;

use romacode_plugin::abi::interact::Interact;
use romacode_plugin::abi::v2;
use romacode_plugin::abi::{Click, Edges, Layout, Rgba, Span, Width, Wrap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Directory,
    File,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: usize,
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub depth: usize,
    pub kind: Kind,
    pub file: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    pub roots: Vec<usize>,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: usize,
    pub depth: usize,
    pub kind: Kind,
    pub name: String,
    pub file: Option<usize>,
    /// Whether this row is the last of its siblings (`└` rather than `├`).
    pub last: bool,
    /// For each ancestor below the top level, whether it was the last of its siblings (no `│` guide when it was).
    pub trail: Vec<bool>,
}

pub type Expanded = BTreeSet<usize>;

/// `buildFileTree`: directories before files, then by name, then by insertion.
pub fn build<'a>(files: impl IntoIterator<Item = &'a str>) -> Tree {
    let mut tree = Tree::default();
    let mut directories: Vec<(String, usize)> = Vec::new();
    for (file, path) in files.into_iter().enumerate() {
        let segments: Vec<&str> = path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();
        let Some((name, parents)) = segments.split_last() else {
            continue;
        };
        let mut parent = None;
        let mut directory = String::new();
        for (depth, segment) in parents.iter().enumerate() {
            if !directory.is_empty() {
                directory.push('/');
            }
            directory.push_str(segment);
            let existing = directories
                .iter()
                .find(|(path, _)| *path == directory)
                .map(|(_, id)| *id);
            let id = existing.unwrap_or_else(|| {
                let id = add(&mut tree, segment, parent, depth, Kind::Directory, None);
                directories.push((directory.clone(), id));
                id
            });
            parent = Some(id);
        }
        add(
            &mut tree,
            name,
            parent,
            parents.len(),
            Kind::File,
            Some(file),
        );
    }
    let order =
        |tree: &Tree, ids: &mut Vec<usize>| ids.sort_by(|left, right| compare(tree, *left, *right));
    let mut roots = std::mem::take(&mut tree.roots);
    order(&tree, &mut roots);
    tree.roots = roots;
    for index in 0..tree.nodes.len() {
        let mut children = std::mem::take(&mut tree.nodes[index].children);
        order(&tree, &mut children);
        tree.nodes[index].children = children;
    }
    tree
}

fn add(
    tree: &mut Tree,
    name: &str,
    parent: Option<usize>,
    depth: usize,
    kind: Kind,
    file: Option<usize>,
) -> usize {
    let id = tree.nodes.len();
    tree.nodes.push(Node {
        id,
        name: name.to_owned(),
        parent,
        children: Vec::new(),
        depth,
        kind,
        file,
    });
    match parent {
        Some(parent) => tree.nodes[parent].children.push(id),
        None => tree.roots.push(id),
    }
    id
}

fn compare(tree: &Tree, left: usize, right: usize) -> std::cmp::Ordering {
    let (a, b) = (&tree.nodes[left], &tree.nodes[right]);
    (a.kind != Kind::Directory)
        .cmp(&(b.kind != Kind::Directory))
        .then_with(|| a.name.encode_utf16().cmp(b.name.encode_utf16()))
        .then(left.cmp(&right))
}

/// `flattenFileTree`: every row, or with `expanded` only the rows under expanded directories.
pub fn flatten(tree: &Tree, expanded: Option<&Expanded>) -> Vec<Row> {
    fn visit(
        tree: &Tree,
        expanded: Option<&Expanded>,
        id: usize,
        depth: usize,
        last: bool,
        trail: &[bool],
        rows: &mut Vec<Row>,
    ) {
        let node = &tree.nodes[id];
        if node.kind == Kind::File {
            rows.push(Row {
                id,
                depth,
                kind: Kind::File,
                name: node.name.clone(),
                file: node.file,
                last,
                trail: trail.to_vec(),
            });
            return;
        }
        let mut chain = vec![node];
        while let [only] = chain
            .last()
            .map_or(&[][..], |last| last.children.as_slice())
            && tree.nodes[*only].kind == Kind::Directory
        {
            chain.push(&tree.nodes[*only]);
        }
        let names: Vec<&str> = chain.iter().map(|node| node.name.as_str()).collect();
        rows.push(Row {
            id,
            depth,
            kind: Kind::Directory,
            name: names.join("/"),
            file: node.file,
            last,
            trail: trail.to_vec(),
        });
        if expanded.is_none_or(|expanded| expanded.contains(&id))
            && let Some(tail) = chain.last()
        {
            let mut below = trail.to_vec();
            if depth >= 1 {
                below.push(last);
            }
            let count = tail.children.len();
            for (index, &child) in tail.children.iter().enumerate() {
                visit(tree, expanded, child, depth + 1, index + 1 == count, &below, rows);
            }
        }
    }
    let mut rows = Vec::new();
    let count = tree.roots.len();
    for (index, &root) in tree.roots.iter().enumerate() {
        visit(tree, expanded, root, 0, index + 1 == count, &[], &mut rows);
    }
    rows
}

/// The directories to expand so `file` shows (`fileTreeFileSelection`).
pub fn parents_of(tree: &Tree, file: usize) -> Option<Expanded> {
    let node = tree
        .nodes
        .iter()
        .find(|node| node.kind == Kind::File && node.file == Some(file))?;
    Some(std::iter::successors(node.parent, |&parent| tree.nodes[parent].parent).collect())
}

/// `orderedPatchFileIndexes`: the files in tree order.
pub fn ordered_files(rows: &[Row]) -> Vec<usize> {
    rows.iter().filter_map(|row| row.file).collect()
}

/// `movePatchFileIndex`: `offset` files from `current` in `files`, clamped; the first when `current` is not there.
pub fn move_file(files: &[usize], current: Option<usize>, offset: i64) -> Option<usize> {
    let first = *files.first()?;
    let Some(index) = current.and_then(|current| files.iter().position(|&file| file == current))
    else {
        return Some(first);
    };
    let last = files.len() as i64 - 1;
    Some(files[(index as i64 + offset).clamp(0, last) as usize])
}

pub fn all_expanded(tree: &Tree) -> Expanded {
    tree.nodes
        .iter()
        .filter(|node| node.kind == Kind::Directory)
        .map(|node| node.id)
        .collect()
}

pub fn toggle(tree: &Tree, expanded: &Expanded, selected: usize) -> Expanded {
    let mut next = expanded.clone();
    if tree
        .nodes
        .get(selected)
        .is_some_and(|node| node.kind == Kind::Directory)
        && !next.remove(&selected)
    {
        next.insert(selected);
    }
    next
}

/// Collapsed chains drop whole leading segments: "a/b/c/d" narrows to "…/c/d" (`truncateDirectoryChain`).
pub fn truncate_directory_chain(name: &str, max: i64) -> String {
    if width(name) <= max {
        return name.to_owned();
    }
    let mut kept: Vec<&str> = Vec::new();
    let mut used = width("…/");
    for segment in name.rsplit('/') {
        let next = width(segment) + i64::from(!kept.is_empty());
        if used + next > max {
            break;
        }
        kept.insert(0, segment);
        used += next;
    }
    if kept.is_empty() {
        return crate::dialogs::open::truncate_file_path(name, max);
    }
    format!("…/{}", kept.join("/"))
}

pub(crate) fn width(text: &str) -> i64 {
    unicode_width::UnicodeWidthStr::width(text) as i64
}

/// Gradient stops the tree is painted with: blue, violet, coral, gold, green (depth 0 to 4, then it repeats the ramp).
const RAMP: [(u8, u8, u8); 5] = [
    (97, 175, 239),
    (198, 120, 221),
    (240, 113, 120),
    (229, 192, 123),
    (152, 195, 121),
];

fn mix(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let blend = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
    Rgba::new(blend(from.r, to.r), blend(from.g, to.g), blend(from.b, to.b), 255)
}

/// The colour at `position` (in stops, fractional) along [`RAMP`], looping past the last stop.
fn ramp(position: f32) -> Rgba {
    let count = RAMP.len();
    let base = position.floor().max(0.0) as usize;
    let (r1, g1, b1) = RAMP[base % count];
    let (r2, g2, b2) = RAMP[(base + 1) % count];
    mix(
        Rgba::new(r1, g1, b1, 255),
        Rgba::new(r2, g2, b2, 255),
        position - position.floor(),
    )
}

/// A directory depth's colour: each level steps 0.7 of a stop along the ramp, so neighbouring levels blend.
fn depth_color(depth: usize) -> Rgba {
    ramp(depth as f32 * 0.7)
}

/// The icon and colour of a file by extension.
fn file_icon(name: &str) -> (&'static str, Rgba) {
    let extension = name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase());
    let rgb = |r, g, b| Rgba::new(r, g, b, 255);
    match extension.as_deref() {
        Some("rs") => ("◆ ", rgb(222, 165, 132)),
        Some("ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs") => ("◆ ", rgb(229, 192, 123)),
        Some("py" | "go" | "c" | "h" | "cpp" | "hpp" | "java" | "rb" | "php" | "lua" | "zig" | "sh") => {
            ("◆ ", rgb(97, 175, 239))
        }
        Some("md" | "mdx" | "txt" | "rst") => ("¶ ", rgb(171, 178, 191)),
        Some("json" | "toml" | "yaml" | "yml" | "ini" | "cfg" | "env") => ("◇ ", rgb(152, 195, 121)),
        Some("lock") => ("◇ ", rgb(110, 118, 129)),
        Some("css" | "scss" | "html" | "vue" | "svg") => ("◆ ", rgb(198, 120, 221)),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "mp3" | "mp4" | "wav") => ("▣ ", rgb(86, 182, 194)),
        Some("csv" | "tsv" | "sql" | "db") => ("▤ ", rgb(209, 154, 102)),
        _ => ("≡ ", rgb(130, 137, 151)),
    }
}

/// A `filled`/`total` bar, its filled cells walking along the ramp, for the header's reviewed count.
fn progress(filled: usize, total: usize, empty: Rgba) -> Vec<Span> {
    const CELLS: usize = 6;
    let lit = if total == 0 { 0 } else { (filled * CELLS).div_ceil(total).min(CELLS) };
    (0..CELLS)
        .map(|cell| {
            if cell < lit {
                Span::new("▰").fg(ramp(cell as f32 * 0.5))
            } else {
                Span::new("▱").fg(empty)
            }
        })
        .collect()
}

pub struct Item<'a> {
    pub file: &'a str,
    pub status: Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Added,
    Deleted,
    Modified,
    Unknown,
}

pub struct Pane<'a> {
    pub width: u16,
    pub files: &'a [Item<'a>],
    pub selected: Option<usize>,
    pub reviewed: &'a dyn Fn(usize) -> bool,
    pub expanded: &'a Expanded,
    pub source: &'a str,
    pub detail: Option<&'a str>,
    pub help: Option<String>,
    pub faint: Rgba,
    pub rail: Rgba,
}

pub fn row_id(row: &Row) -> String {
    format!("t:{}", row.id)
}

/// What a row of the tree shows: a row that shows the same is kept ([`v2::View::memo`]), so a view at 1,000 files
/// sends the host one keep a row, not the row.
#[derive(Clone, PartialEq)]
struct Line {
    guides: Vec<(&'static str, Rgba)>,
    marker: &'static str,
    marker_color: Rgba,
    name: String,
    name_color: Option<Rgba>,
    selected: bool,
    foreground: &'static str,
    status: &'static str,
    status_color: &'static str,
}

pub fn pane(input: &Pane<'_>, tree: &Tree, cx: &mut v2::View<'_>) -> v2::Node {
    let surface = "background.raised.base";
    let content_width = (i64::from(input.width) - 6).max(0);
    let reviewed_count = (0..input.files.len())
        .filter(|&file| (input.reviewed)(file))
        .count();
    let mut switch = vec![
        v2::Node::text([Span::new(input.source).bold()])
            .fg("text.action.secondary.base")
            .wrap(Wrap::None)
            .layout(Layout::default().shrink(false)),
    ];
    if let Some(detail) = input.detail {
        switch.push(
            v2::Node::text([Span::new(format!(" · {detail}"))])
                .fg("text.muted")
                .wrap(Wrap::None)
                .truncate()
                .layout(Layout::default().grow().min_width(0)),
        );
    }
    let header = v2::Node::row(vec![
        v2::Node::row(switch)
            .layout(Layout::default().grow().min_width(0))
            .on_click(Click::command(super::SOURCE)),
        v2::Node::text({
            let mut spans = progress(reviewed_count, input.files.len(), input.faint);
            spans.push(Span::new(format!(" {reviewed_count}/{}", input.files.len())));
            spans
        })
            .fg("text.muted")
            .wrap(Wrap::None)
            .layout(Layout::default().shrink(false)),
    ])
    .gap(1)
    .layout(
        Layout::default()
            .height(Width::Cells(1))
            .shrink(false)
            .margin(Edges {
                bottom: 1,
                ..Edges::default()
            }),
    );

    let rows: Vec<v2::ListItem> = flatten(tree, Some(input.expanded))
        .into_iter()
        .map(|row| {
            let selected = row.file.is_some() && row.file == input.selected;
            let reviewed = row.file.is_some_and(|file| (input.reviewed)(file));
            let foreground = match () {
                _ if row.kind == Kind::Directory => "text.muted",
                _ if selected => "text.action.primary.selected",
                _ if reviewed => "text.muted",
                _ => "text.base",
            };
            let rail = input.rail;
            let depth = (row.depth as i64)
                .min(((content_width - 3) / 2).max(0))
                .max(0) as usize;
            // Columns 1..depth: a gradient guide per ancestor, then this row's own connector; deeper levels than
            // fit drop their leftmost guides.
            let mut guides: Vec<(&'static str, Rgba)> = Vec::new();
            let hidden = row.depth - depth;
            for level in (1 + hidden)..row.depth {
                let ancestor_last = row.trail.get(level - 1).copied().unwrap_or(false);
                let guide = if ancestor_last { "  " } else { "│ " };
                guides.push((guide, mix(depth_color(level), rail, 0.55)));
            }
            if depth > 0 {
                let connector = if row.last { "└ " } else { "├ " };
                guides.push((connector, mix(depth_color(row.depth), rail, 0.35)));
            }
            let (marker, marker_color, name_color) = match row.kind {
                Kind::File => {
                    let (icon, color) = file_icon(&row.name);
                    (icon, color, None)
                }
                Kind::Directory => {
                    let color = depth_color(row.depth);
                    let marker = if input.expanded.contains(&row.id) { "▾ " } else { "▸ " };
                    (marker, color, Some(mix(color, input.faint, 0.15)))
                }
            };
            let indent_width: i64 = guides.iter().map(|(text, _)| width(text)).sum();
            let name_width = content_width - indent_width - width(marker);
            let name = match row.kind {
                Kind::Directory => truncate_directory_chain(&row.name, name_width),
                Kind::File => crate::dialogs::open::truncate_file_path(&row.name, name_width),
            };
            let item = row.file.and_then(|file| input.files.get(file));
            let (status, status_color) = match item.map(|item| item.status) {
                None => ("", "text.muted"),
                Some(_) if reviewed => ("✓", "text.muted"),
                Some(Status::Modified) => ("M", "text.muted"),
                Some(Status::Added) => ("A", "diff.text.added"),
                Some(Status::Deleted) => ("D", "diff.text.removed"),
                Some(Status::Unknown) => ("?", "text.muted"),
            };
            let line = Line {
                guides,
                marker,
                marker_color,
                name,
                name_color,
                selected,
                foreground,
                status,
                status_color,
            };
            let id = row_id(&row);
            v2::ListItem::new(
                cx.memo(id.clone(), line.clone(), |_| row_node(id, &line, surface)),
                1,
            )
        })
        .collect();
    // A windowed list, as the cards are: only the rows near the view are built, so 1,000 files stay within what the
    // host builds for one tree at once.
    let scroll = v2::Node::list(rows)
        .with_id(super::TREE)
        .layout(Layout::default().grow().min_height(Width::Cells(0)));

    let mut body = vec![header, scroll];
    if let Some(help) = &input.help {
        body.push(
            v2::Node::column(vec![
                v2::Node::text([
                    Span::new(help.clone()).fg("text.base"),
                    Span::new(" help").fg("text.muted"),
                ])
                .wrap(Wrap::None)
                .on_click(Click::command(super::HELP)),
            ])
            .padding_sides(Edges {
                top: 1,
                bottom: 1,
                ..Edges::default()
            })
            .layout(Layout::default().shrink(false)),
        );
    }
    let body = v2::Node::column(body)
        .bg(surface)
        .padding_sides(Edges {
            bottom: 1,
            left: 2,
            right: 2,
            ..Edges::default()
        })
        .layout(
            Layout::default()
                .grow()
                .min_width(0)
                .min_height(Width::Cells(0)),
        );
    v2::Node::column(vec![
        v2::Node::column(Vec::new())
            .bg(surface)
            .layout(Layout::default().height(Width::Cells(1)).shrink(false)),
        body,
    ])
    .layout(
        Layout::default()
            .width(Width::Cells(input.width))
            .height(Width::Percent(100.0))
            .min_width(0)
            .min_height(Width::Cells(0))
            .shrink(false),
    )
}

fn row_node(id: String, line: &Line, surface: &'static str) -> v2::Node {
    let mut name = Span {
        bold: line.selected || line.name_color.is_some(),
        ..Span::new(line.name.clone())
    };
    if let Some(color) = line.name_color {
        name = name.fg(color);
    }
    let mut lead: Vec<Span> = line
        .guides
        .iter()
        .map(|(text, color)| Span::new(*text).fg(*color))
        .collect();
    lead.push(Span::new(line.marker).fg(line.marker_color));
    v2::Node::row(vec![
        v2::Node::text(lead)
        .wrap(Wrap::None)
        .layout(Layout::default().shrink(false)),
        v2::Node::text([name])
            .fg(line.foreground)
            .wrap(Wrap::None)
            .truncate()
            .layout(Layout::default().grow().min_width(0).margin(Edges {
                right: 1,
                ..Edges::default()
            })),
        v2::Node::text([Span::new(line.status)])
            .fg(line.status_color)
            .wrap(Wrap::None)
            .layout(Layout::default().width(Width::Cells(1)).shrink(false)),
    ])
    .with_id(id)
    .bg(surface)
    .interact(Interact {
        pointer: true,
        hover: Some("background.raised.high".into()),
        ..Interact::default()
    })
    .layout(
        Layout::default()
            .width(Width::Percent(100.0))
            .height(Width::Cells(1))
            .shrink(false),
    )
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_know_their_connectors() {
        let tree = build(["a/x/1.rs", "a/x/2.rs", "a/y.rs", "z.md"]);
        let rows = flatten(&tree, None);
        let shape: Vec<(&str, usize, bool, Vec<bool>)> = rows
            .iter()
            .map(|r| (r.name.as_str(), r.depth, r.last, r.trail.clone()))
            .collect();
        assert_eq!(
            shape,
            vec![
                ("a", 0, false, vec![]),
                ("x", 1, false, vec![]),
                ("1.rs", 2, false, vec![false]),
                ("2.rs", 2, true, vec![false]),
                ("y.rs", 1, true, vec![]),
                ("z.md", 0, true, vec![]),
            ]
        );
    }

    #[test]
    fn gradient_changes_with_depth_and_stays_opaque() {
        assert_ne!(depth_color(0), depth_color(1));
        assert_eq!(depth_color(0).a, 255);
        assert_eq!(file_icon("main.rs").0, "◆ ");
        assert_eq!(file_icon("LICENSE").0, "≡ ");
    }
}

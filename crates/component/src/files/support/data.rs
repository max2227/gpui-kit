//! File data models shared by the file views.

use std::collections::BTreeMap;

use gpui::SharedString;
use gpui_kit_assets::IconName;
use jiff::Timestamp;

/// One entry of a directory: a folder, or a file with its size; both with
/// when they last changed.
#[derive(Clone, Debug, PartialEq)]
pub struct DirEntry {
    name: SharedString,
    size: Option<u64>,
    modified: Timestamp,
}

impl DirEntry {
    /// A folder named `name`, last changed at `modified`.
    pub fn folder(name: impl Into<SharedString>, modified: Timestamp) -> Self {
        Self {
            name: name.into(),
            size: None,
            modified,
        }
    }

    /// A file named `name`, `size` bytes, last changed at `modified`.
    pub fn file(name: impl Into<SharedString>, size: u64, modified: Timestamp) -> Self {
        Self {
            name: name.into(),
            size: Some(size),
            modified,
        }
    }

    /// Its name.
    pub fn name(&self) -> &SharedString {
        &self.name
    }

    /// Whether it is a folder.
    pub fn is_folder(&self) -> bool {
        self.size.is_none()
    }

    /// A file's size in bytes; none for a folder.
    pub fn size(&self) -> Option<u64> {
        self.size
    }

    /// When it last changed.
    pub fn modified(&self) -> Timestamp {
        self.modified
    }
}

/// Entries as a listing first shows them: folders first, then by name.
pub(crate) fn listed(entries: Vec<DirEntry>) -> Vec<DirEntry> {
    let mut entries = entries;
    entries.sort_by(|a, b| {
        b.is_folder()
            .cmp(&a.is_folder())
            .then_with(|| a.name().to_lowercase().cmp(&b.name().to_lowercase()))
    });
    entries
}

/// A folder of the tree being built: its folders and its files, each by name.
#[derive(Default)]
pub(crate) struct Folder {
    pub(crate) folders: BTreeMap<String, Folder>,
    pub(crate) files: Vec<String>,
}

impl Folder {
    /// Paths with `/` between folders, gathered into the folders that hold them.
    pub(crate) fn of<'a>(paths: impl IntoIterator<Item = &'a str>) -> Self {
        let mut root = Folder::default();
        for path in paths {
            let mut parts: Vec<&str> = path.split('/').collect();
            let file = parts.pop().expect("a path has a name").to_string();
            let folder = parts.iter().fold(&mut root, |folder, part| {
                folder.folders.entry((*part).to_string()).or_default()
            });
            folder.files.push(file);
        }
        root
    }
}

/// One node of an archive's tree: its key, its label, an icon, a note and its
/// children.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TreeNode {
    key: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    note: Option<SharedString>,
    children: Vec<TreeNode>,
}

impl TreeNode {
    /// A leaf under `key` named `label`.
    pub(crate) fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            note: None,
            children: Vec::new(),
        }
    }

    /// Quiet text at the row's end.
    pub(crate) fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// An icon before the label.
    pub(crate) fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds nodes under it.
    pub(crate) fn children(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children.extend(nodes);
        self
    }

    /// Its key.
    pub(crate) fn key(&self) -> &SharedString {
        &self.key
    }

    /// Its label.
    pub(crate) fn label(&self) -> &SharedString {
        &self.label
    }

    /// Its icon, if it has one.
    pub(crate) fn icon_name(&self) -> Option<IconName> {
        self.icon
    }

    /// Its trailing note, if it has one.
    pub(crate) fn note_text(&self) -> Option<&SharedString> {
        self.note.as_ref()
    }

    /// Its children.
    pub(crate) fn child_nodes(&self) -> &[TreeNode] {
        &self.children
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_shows_folders_first_then_by_name() {
        let at = Timestamp::UNIX_EPOCH;
        let entries = vec![
            DirEntry::file("notes.md", 900, at),
            DirEntry::folder("Photos", at),
            DirEntry::file("archive.zip", 50_000, at),
            DirEntry::folder("apps", at),
        ];
        let names: Vec<_> = listed(entries)
            .into_iter()
            .map(|entry| entry.name().to_string())
            .collect();
        assert_eq!(names, ["apps", "Photos", "archive.zip", "notes.md"]);
    }
}

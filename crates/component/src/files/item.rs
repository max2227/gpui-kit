use gpui::{App, ElementId, IntoElement, RenderOnce, Window};
use jiff::Timestamp;

use super::FileIcon;
use super::support::{data::DirEntry, format, list::ListItem};

/// A file's size and when it changed, or a folder's word and when it changed.
pub(crate) fn detail(entry: &DirEntry, now: Timestamp) -> String {
    let when = format::relative(entry.modified(), now);
    match entry.size() {
        Some(bytes) => format!("{} · {when}", format::file_size(bytes, false)),
        None => format!("Folder · {when}"),
    }
}

/// A file or folder as a row: its icon and name over its size and when it
/// changed. It draws as one row of the file views' selectable lists.
///
/// ```
/// use gpui_component::files::DirEntry;
/// use gpui_component::files::FileItem;
/// use jiff::Timestamp;
///
/// let row = FileItem::new("row", DirEntry::file("notes.md", 1_200, Timestamp::UNIX_EPOCH));
/// ```
#[derive(IntoElement)]
pub struct FileItem {
    id: ElementId,
    entry: DirEntry,
}

impl FileItem {
    /// A row under `id` for `entry`.
    pub fn new(id: impl Into<ElementId>, entry: DirEntry) -> Self {
        Self {
            id: id.into(),
            entry,
        }
    }
}

fn as_list_item(item: FileItem) -> ListItem {
    let detail = detail(&item.entry, format::now());
    ListItem::new(item.id, item.entry.name().clone())
        .leading(FileIcon::entry(&item.entry))
        .description(detail)
}

impl RenderOnce for FileItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        as_list_item(self)
    }
}

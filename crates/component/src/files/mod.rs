//! File components for GPUI Kit: explorers, grids, previews, archives,
//! searches, duplicates and transfers.
//!
//! These are controlled, stateless `RenderOnce` elements. The host owns the
//! file data and receives requested changes through the `on_*` builders; local
//! keyed state only holds view state such as the keyboard cursor and sort
//! order.
//!
//! Ported from `ely-files`, Copyright (c) 2026 Ely GPUI Component
//! contributors, under the MIT license retained in this directory's
//! `LICENSE` file.

use std::rc::Rc;

use gpui::{App, Window};

mod archive;
mod columns;
mod duplicates;
mod explorer;
mod grid;
mod icon;
mod item;
mod operation;
mod preview;
mod recent;
mod search;
mod support;
mod transfer;
mod transfers;

#[cfg(test)]
mod tests;

pub(crate) type OnEntry = Rc<dyn Fn(&DirEntry, &mut Window, &mut App)>;

pub use archive::{ArchiveEntry, ArchiveViewer};
pub use duplicates::{DuplicateFinder, Duplicates};
pub use explorer::{FileExplorer, FileView};
pub use grid::FileGrid;
pub use icon::FileIcon;
pub use item::FileItem;
pub use operation::{FileOperation, FileOperationProgress};
pub use preview::FilePreview;
pub use recent::{RecentFile, RecentFiles};
pub use search::{FileSearch, FoundFile};
pub use support::data::DirEntry;
pub use support::icon::IconTheme;
pub use support::measures::IconSize;
pub use transfer::{Transfer, TransferState};
pub use transfers::{DownloadManager, TransferQueue};

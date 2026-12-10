//! Semantic sizes and color roles for the file views.

use gpui::{Hsla, Rems, rems};
use gpui_kit_assets::IconName;

use crate::{Size, Theme};

/// A size for a file icon.
/// The complete file-icon scale, including sizes no current view uses.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconSize {
    /// 12 px.
    Xs,
    /// 14 px.
    Sm,
    /// 16 px.
    #[default]
    Md,
    /// 20 px.
    Lg,
    /// 24 px.
    Xl,
    /// 32 px.
    Xxl,
}

impl From<IconSize> for Size {
    fn from(size: IconSize) -> Self {
        match size {
            IconSize::Xs => Size::XSmall,
            IconSize::Sm => Size::Small,
            IconSize::Md => Size::Medium,
            IconSize::Lg | IconSize::Xl => Size::Large,
            IconSize::Xxl => Size::Size(gpui::px(32.0)),
        }
    }
}

/// File views' measures, expressed on the theme's rem scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FileSizes {
    /// A tile in a grid of files, wide.
    pub(crate) tile: Rems,
    /// A column of a folder along a path, wide.
    pub(crate) column: Rems,
    /// The columns view, tall.
    pub(crate) columns: Rems,
}

/// The file views' measures; a fixed default scale like GPUI Component's
/// spacing scale, so zoom moves every file view together.
pub(crate) fn file_sizes() -> FileSizes {
    FileSizes {
        tile: rems(6.0),
        column: rems(12.5),
        columns: rems(18.0),
    }
}

/// A stable width for labels in dense rows.
pub(crate) fn label_width() -> Rems {
    rems(10.0)
}

/// The semantic color roles the file views use, resolved from the active
/// theme rather than embedded at call sites.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Palette {
    pub(crate) fg: Hsla,
    pub(crate) fg_muted: Hsla,
    pub(crate) fg_subtle: Hsla,
    pub(crate) border: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) active: Hsla,
    pub(crate) sunken: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) success: Hsla,
}

impl Palette {
    /// Reads the file roles from `theme`.
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            fg: theme.foreground,
            fg_muted: theme.muted_foreground,
            fg_subtle: theme.muted_foreground.opacity(0.7),
            border: theme.border,
            hover: theme.list_hover,
            active: theme.list_active,
            sunken: theme.muted,
            danger: theme.danger,
            success: theme.success,
        }
    }
}

/// Whether a file's state is dangerous or successful, with its icon and tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Severity {
    /// Something worked.
    Success,
    /// Something failed or cannot be undone.
    Danger,
}

impl Severity {
    /// Its icon.
    pub(crate) fn icon(self) -> IconName {
        match self {
            Self::Success => IconName::CircleCheck,
            Self::Danger => IconName::CircleAlert,
        }
    }

    /// Its color.
    pub(crate) fn color(self, colors: &Palette) -> Hsla {
        match self {
            Self::Success => colors.success,
            Self::Danger => colors.danger,
        }
    }
}

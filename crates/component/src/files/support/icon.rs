//! File icons: the bundled map and the host's optional overrides.

use std::{collections::HashMap, sync::LazyLock};

use gpui::{App, Global, Hsla, IntoElement, RenderOnce, Styled as _, Window};
pub(crate) use gpui_kit_assets::IconName;

use crate::Sizable as _;

use super::measures::IconSize;

/// Which icon a file shows: a host's rules by name and by extension, laid
/// over the bundled map. Without one, the bundled map alone.
#[derive(Clone, Default)]
pub struct IconTheme {
    names: HashMap<String, IconName>,
    extensions: HashMap<String, IconName>,
}

impl Global for IconTheme {}

impl IconTheme {
    /// A file of this exact name, in any case: `Cargo.toml`, `Dockerfile`.
    pub fn name(mut self, name: &str, icon: IconName) -> Self {
        self.names.insert(name.to_lowercase(), icon);
        self
    }

    /// Files ending in this extension, given without its dot.
    pub fn extension(mut self, extension: &str, icon: IconName) -> Self {
        self.extensions.insert(extension.to_lowercase(), icon);
        self
    }

    /// Serves every window from now on.
    pub fn apply(self, cx: &mut App) {
        log::info!(
            "file icon theme: {} names, {} extensions",
            self.names.len(),
            self.extensions.len()
        );
        cx.set_global(self);
        cx.refresh_windows();
    }

    /// The icon for a file of this name.
    pub fn file(&self, name: &str) -> IconName {
        let name = name.to_lowercase();
        let extension = name.rsplit_once('.').map(|(_, extension)| extension);
        self.names
            .get(&name)
            .or_else(|| extension.and_then(|extension| self.extensions.get(extension)))
            .copied()
            .unwrap_or_else(|| icon_for(extension))
    }
}

/// A Lucide icon at one of the file views' sizes and a semantic color.
#[derive(IntoElement)]
pub(crate) struct Icon {
    name: IconName,
    size: IconSize,
    color: Hsla,
}

impl Icon {
    pub(crate) fn new(name: IconName) -> Self {
        Self {
            name,
            size: IconSize::Md,
            color: gpui::transparent_black(),
        }
    }

    pub(crate) fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        crate::Icon::new(self.name)
            .with_size(self.size)
            .text_color(self.color)
    }
}

static DEFAULT: LazyLock<IconTheme> = LazyLock::new(IconTheme::default);

/// The host's icon theme, or the bundled map alone.
pub(crate) fn icon_theme(cx: &App) -> &IconTheme {
    cx.try_global::<IconTheme>().unwrap_or(&DEFAULT)
}

/// The icon a file's name suggests.
pub(crate) fn file_icon(name: &str, cx: &App) -> IconName {
    icon_theme(cx).file(name)
}

/// The bundled icon for a file by its extension, in lower case.
fn icon_for(extension: Option<&str>) -> IconName {
    match extension {
        Some(
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "swift" | "c" | "h" | "cpp" | "java"
            | "kt" | "rb" | "php" | "css" | "html",
        ) => IconName::FileCode,
        Some("sh" | "zsh" | "bash" | "command") => IconName::FileTerminal,
        Some("toml" | "yaml" | "yml" | "ini" | "lock" | "env" | "conf") => IconName::FileCog,
        Some("json") => IconName::FileCode,
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "heic" | "bmp" | "tiff") => {
            IconName::FileImage
        }
        Some("mp3" | "wav" | "flac" | "aac" | "m4a" | "ogg" | "aiff") => IconName::FileMusic,
        Some("mp4" | "mov" | "mkv" | "webm" | "avi") => IconName::FileVideoCamera,
        Some("zip" | "tar" | "gz" | "tgz" | "rar" | "7z") => IconName::FileArchive,
        Some("csv" | "xls" | "xlsx" | "numbers") => IconName::FileSpreadsheet,
        Some("ttf" | "otf" | "woff" | "woff2") => IconName::FileType,
        Some("md" | "txt" | "rtf" | "pdf" | "doc" | "docx" | "pages") => IconName::FileText,
        _ => IconName::File,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_picks_its_icon_by_its_last_extension() {
        assert_eq!(IconTheme::default().file("main.RS"), IconName::FileCode);
        assert_eq!(IconTheme::default().file("lift.PNG"), IconName::FileImage);
        assert_eq!(IconTheme::default().file("notes.md"), IconName::FileText);
        assert_eq!(
            IconTheme::default().file("backup.tar.gz"),
            IconName::FileArchive
        );
        assert_eq!(IconTheme::default().file(".env"), IconName::FileCog);
        assert_eq!(
            IconTheme::default().file("take.mov"),
            IconName::FileVideoCamera
        );
        assert_eq!(IconTheme::default().file("Makefile"), IconName::File);
    }

    #[test]
    fn an_owner_rules_come_before_the_bundled_map() {
        let theme = IconTheme::default()
            .name("Cargo.toml", IconName::Package)
            .extension("RS", IconName::Braces);
        assert_eq!(theme.file("cargo.TOML"), IconName::Package);
        assert_eq!(theme.file("main.rs"), IconName::Braces);
        assert_eq!(theme.file("deploy.toml"), IconName::FileCog);
    }
}

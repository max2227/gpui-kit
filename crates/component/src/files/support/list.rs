//! List primitives used by the file views.
//!
//! These are deliberately small, stateless `RenderOnce` elements. They keep
//! the file components' API: a host passes rows and controlled selection, and
//! local keyed state only tracks the keyboard cursor.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::*, rems,
};

use crate::{
    ActiveTheme as _, Icon, Sizable as _,
    breadcrumb::{Breadcrumb, BreadcrumbItem},
};

use super::{
    data::{DirEntry, TreeNode},
    icon::{IconName, file_icon},
    measures::{IconSize, Palette, label_width},
    scroll::tab_stop,
    text::{Ellipsis, LEADING},
};

type OnEntry = Rc<dyn Fn(&DirEntry, &mut Window, &mut App)>;

/// Gets the level pressed in a path, zero at the root.
pub(crate) type OnClimb = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Gets the name of a row picked.
pub(crate) type OnValue = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One row of a list: something to lead with, a title, a line under it and
/// something at its end.
#[derive(IntoElement)]
pub(crate) struct ListItem {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    selected: bool,
    current: bool,
    disabled: bool,
    place: Option<(usize, usize)>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ListItem {
    /// A row under `id` titled `title`.
    pub(crate) fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            leading: None,
            trailing: None,
            selected: false,
            current: false,
            disabled: false,
            place: None,
            on_click: None,
        }
    }

    /// A second line, quieter than the title.
    pub(crate) fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// An icon or another element before the text.
    pub(crate) fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// A time, count or action after the text.
    pub(crate) fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Marks it chosen.
    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Rings the row the keyboard is on, in a list that has focus.
    pub(crate) fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Tells assistive tech its place among the list's rows, from one.
    pub(crate) fn place(mut self, at: usize, of: usize) -> Self {
        self.place = Some((at, of));
        self
    }

    /// Makes the row pressable; the press keeps focus where it is.
    pub(crate) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }
}

impl RenderOnce for ListItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = Palette::of(theme);
        let line = |text: SharedString| {
            div()
                .min_w_0()
                .line_height(gpui::relative(LEADING))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(Ellipsis::new(text))
        };
        div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(self.title.clone())
            .aria_selected(self.selected)
            .when(self.current, |row| row.aria_active_descendant())
            .when_some(self.description.clone(), |row, text| {
                row.aria_description(text)
            })
            .when_some(self.place, |row, (at, of)| {
                row.aria_position_in_set(at).aria_size_of_set(of)
            })
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_1p5()
            .min_h(rems(2.0))
            .w_full()
            .rounded(theme.radius)
            .border_1()
            .border_color(if self.current {
                theme.ring
            } else {
                gpui::transparent_black()
            })
            .when(self.selected, |row| {
                row.debug_selector(|| format!("item-selected-{}", self.title))
                    .bg(colors.active)
            })
            .when(self.disabled, |row| row.opacity(0.5))
            .when_some(self.on_click.filter(|_| !self.disabled), |row, on_click| {
                row.cursor_pointer()
                    .when(!self.selected, |row| {
                        row.hover(|style| style.bg(colors.hover))
                    })
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .children(self.leading.map(|leading| div().flex_none().child(leading)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(line(self.title).text_sm().text_color(if self.disabled {
                        colors.fg_muted
                    } else {
                        colors.fg
                    }))
                    .children(self.description.map(|text| {
                        line(text)
                            .debug_selector(|| "item-description".into())
                            .text_xs()
                            .text_color(colors.fg_muted)
                    })),
            )
            .children(self.trailing.map(|trailing| {
                div()
                    .flex_none()
                    .text_xs()
                    .text_color(colors.fg_subtle)
                    .child(trailing)
            }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    One,
    Toggle,
    Range,
    #[allow(dead_code)]
    All,
}

/// The selection after picking row `at`, a range reaching back to `anchor`.
fn picked(
    keys: &[SharedString],
    selected: &[SharedString],
    anchor: usize,
    at: usize,
    pick: Pick,
) -> Vec<SharedString> {
    let (low, high) = (anchor.min(at), anchor.max(at));
    keys.iter()
        .enumerate()
        .filter(|(ix, key)| match pick {
            Pick::One => *ix == at,
            Pick::Toggle => selected.contains(key) != (*ix == at),
            Pick::Range => (low..=high).contains(ix),
            Pick::All => true,
        })
        .map(|(_, key)| key.clone())
        .collect()
}

#[derive(Default)]
struct Cursor {
    at: usize,
    anchor: usize,
    keys: Option<(SharedString, SharedString)>,
    scroll: ScrollHandle,
    seen: Option<Vec<SharedString>>,
    sent: Option<Vec<SharedString>>,
    armed: bool,
}

/// Rows you select. A press picks one; with `multiple`, Cmd-press adds or
/// drops one and Shift-press takes the range from the last pick. Up and Down
/// move, Shift with them extends, Space toggles, and Enter activates the row
/// on its release.
#[derive(IntoElement)]
pub(crate) struct SelectableList {
    id: ElementId,
    base: Div,
    rows: Vec<(SharedString, ListItem)>,
    selected: Vec<SharedString>,
    multiple: bool,
    label: Option<SharedString>,
    rows_changed: Option<Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>>,
    on_activate: Option<OnValue>,
}

impl SelectableList {
    /// An empty list under `id`; one row chosen at a time unless `multiple`.
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            base: div(),
            rows: Vec::new(),
            selected: Vec::new(),
            multiple: false,
            label: None,
            rows_changed: None,
            on_activate: None,
        }
    }

    /// A row under `key`, which the selection names it by.
    pub(crate) fn row(mut self, key: impl Into<SharedString>, item: ListItem) -> Self {
        self.rows.push((key.into(), item));
        self
    }

    /// The keys of the rows chosen.
    pub(crate) fn selected(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Names the list for assistive tech.
    #[allow(dead_code)]
    pub(crate) fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Lets more than one row be chosen.
    #[allow(dead_code)]
    pub(crate) fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Enter, or a double press, on a row.
    pub(crate) fn on_activate(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }

    /// Gets the keys now selected, in row order.
    pub(crate) fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.rows_changed = Some(Rc::new(handler));
        self
    }
}

impl gpui::Styled for SelectableList {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for SelectableList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.rows.len();
        let focus = tab_stop((self.id.clone(), "focus").into(), true, window, cx);
        let focused = focus.is_focused(window);
        let cursor =
            window.use_keyed_state((self.id.clone(), "cursor"), cx, |_, _| Cursor::default());
        let keys: Rc<[SharedString]> = self.rows.iter().map(|(key, _)| key.clone()).collect();
        if cursor.read(cx).seen.as_ref() != Some(&self.selected) {
            cursor.update(cx, |cursor, _| {
                let echo = cursor.sent.take().as_ref() == Some(&self.selected);
                if let Some(first) = self.selected.first().filter(|_| !echo) {
                    cursor.keys = Some((first.clone(), first.clone()));
                }
                cursor.seen = Some(self.selected.clone());
            });
        }
        let (at, anchor, scroll) = {
            let cursor = cursor.read(cx);
            let place = |key: Option<&SharedString>, ix: usize| {
                key.and_then(|key| keys.iter().position(|row| row == key))
                    .unwrap_or(ix.min(count.saturating_sub(1)))
            };
            let held = cursor.keys.as_ref();
            (
                place(held.map(|keys| &keys.0), cursor.at),
                place(held.map(|keys| &keys.1), cursor.anchor),
                cursor.scroll.clone(),
            )
        };
        if (at, anchor) != (cursor.read(cx).at, cursor.read(cx).anchor) {
            cursor.update(cx, |cursor, _| (cursor.at, cursor.anchor) = (at, anchor));
        }
        let off: Rc<[bool]> = self
            .rows
            .iter()
            .map(|(_, item)| item.is_disabled())
            .collect();
        let selected = self.selected;
        let multiple = self.multiple;
        let pick: Rc<dyn Fn(usize, Pick, &mut Window, &mut App)> = {
            let (id, keys, selected, cursor, on_change) = (
                self.id.clone(),
                keys.clone(),
                selected.clone(),
                cursor.clone(),
                self.rows_changed,
            );
            Rc::new(move |ix, how, window, cx| {
                let how = match (multiple, how) {
                    (true, how) => how,
                    (false, Pick::All) => return,
                    (false, _) => Pick::One,
                };
                let next: Vec<SharedString> =
                    picked(&keys, &selected, cursor.read(cx).anchor, ix, how);
                cursor.update(cx, |cursor, cx| {
                    cursor.at = ix;
                    if how != Pick::Range {
                        cursor.anchor = ix;
                    }
                    cursor.keys = Some((
                        keys[ix].clone(),
                        keys[cursor.anchor.min(keys.len() - 1)].clone(),
                    ));
                    cursor.scroll.scroll_to_item(ix);
                    cursor.sent = Some(next.clone());
                    cx.notify();
                });
                log::info!("selectable list {id:?}: {next:?}");
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };
        let activate: OnValue = {
            let (id, on_activate) = (self.id.clone(), self.on_activate);
            Rc::new(move |key, window, cx| {
                log::info!("selectable list {id:?}: activated {key}");
                if let Some(on_activate) = &on_activate {
                    on_activate(key, window, cx);
                }
            })
        };
        let rows: Vec<_> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(ix, (key, item))| {
                let (pick, focus, activate) = (pick.clone(), focus.clone(), activate.clone());
                item.selected(selected.contains(&key))
                    .place(ix + 1, count)
                    .current(focused && ix == at)
                    .on_click(move |event, window, cx| {
                        let held = event.modifiers();
                        let how = match (held.shift, held.platform) {
                            (true, _) => Pick::Range,
                            (false, true) => Pick::Toggle,
                            _ => Pick::One,
                        };
                        window.focus(&focus, cx);
                        pick(ix, how, window, cx);
                        if event.click_count() == 2 {
                            activate(&key, window, cx);
                        }
                    })
            })
            .collect();
        let (lifted, released, barred_rows, keyed) =
            (cursor.clone(), activate.clone(), off.clone(), keys);
        self.base
            .id(self.id)
            .role(Role::List)
            .when_some(self.label, |list, label| list.aria_label(label))
            .track_focus(&focus)
            .track_scroll(&scroll)
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_0p5()
            .on_key_up(move |event, window, cx| {
                if event.keystroke.key != "enter" || count == 0 {
                    return;
                }
                let (armed, at) = lifted.update(cx, |cursor, _| {
                    (std::mem::take(&mut cursor.armed), cursor.at.min(count - 1))
                });
                if !armed {
                    return;
                }
                cx.stop_propagation();
                if barred_rows[at] {
                    return;
                }
                released(&keyed[at], window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if count == 0 {
                    return;
                }
                let held = &event.keystroke.modifiers;
                let at = cursor.read(cx).at.min(count - 1);
                let extend = if held.shift { Pick::Range } else { Pick::One };
                let open = |ix: &usize| !off[*ix];
                let key = event.keystroke.key.as_str();
                let (to, how) = match key {
                    "down" => ((at + 1..count).find(open), extend),
                    "up" => ((0..at).rev().find(open), extend),
                    "home" => ((0..count).find(open), extend),
                    "end" => ((0..count).rev().find(open), extend),
                    "space" => (Some(at).filter(open), Pick::Toggle),
                    "enter" => {
                        cx.stop_propagation();
                        cursor.update(cx, |cursor, _| cursor.armed = !held.modified());
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(to) = to {
                    pick(to, how, window, cx);
                }
            })
            .children(rows)
    }
}

/// A directory's path from the root down as a breadcrumb; a press on a level
/// climbs to it.
pub(crate) fn path_bar(
    id: impl Into<ElementId>,
    path: &[SharedString],
    on_climb: Option<OnClimb>,
) -> impl IntoElement {
    let breadcrumb = Breadcrumb::new().children(path.iter().enumerate().map(|(level, name)| {
        let crumb = BreadcrumbItem::new(name.clone());
        match &on_climb {
            Some(on_climb) => {
                let on_climb = on_climb.clone();
                crumb.on_click(move |_, window, cx| on_climb(level, window, cx))
            }
            None => crumb,
        }
    }));
    div().id(id).child(breadcrumb)
}

/// A directory's entries in columns: name, size, and when each changed. A
/// header sorts by its column and a second press reverses it; folders stay
/// first. Enter or a double press opens an entry; the path above climbs.
#[derive(IntoElement)]
pub(crate) struct DirectoryListing {
    id: ElementId,
    path: Vec<SharedString>,
    entries: Vec<DirEntry>,
    selected: Option<SharedString>,
    on_select: Option<OnValue>,
    on_open: Option<OnEntry>,
    on_climb: Option<OnClimb>,
}

impl DirectoryListing {
    /// `path` names each level from the root down to this directory.
    pub(crate) fn new(
        id: impl Into<ElementId>,
        path: impl IntoIterator<Item = impl Into<SharedString>>,
        entries: impl IntoIterator<Item = DirEntry>,
    ) -> Self {
        let path: Vec<SharedString> = path.into_iter().map(Into::into).collect();
        assert!(!path.is_empty(), "a listing needs the directory it lists");
        Self {
            id: id.into(),
            path,
            entries: entries.into_iter().collect(),
            selected: None,
            on_select: None,
            on_open: None,
            on_climb: None,
        }
    }

    /// The entry picked, by name.
    pub(crate) fn selected(mut self, name: impl Into<SharedString>) -> Self {
        let name = name.into();
        if !self.entries.iter().any(|entry| *entry.name() == name) {
            log::error!(
                "directory listing {:?}: no entry {name}; none picked",
                self.id
            );
        }
        self.selected = Some(name);
        self
    }

    /// Gets the name of the entry picked.
    pub(crate) fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Runs with the entry opened by Enter or a double press.
    pub(crate) fn on_open(
        mut self,
        handler: impl Fn(&DirEntry, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }

    /// Gets the level pressed in the path, zero at the root.
    pub(crate) fn on_climb(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_climb = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Column {
    Name,
    Size,
    Modified,
}

impl RenderOnce for DirectoryListing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let order =
            window.use_keyed_state((self.id.clone(), "order"), cx, |_, _| (Column::Name, true));
        let picked_key =
            super::scroll::use_seeded((self.id.clone(), "picked"), self.selected, window, cx);
        let (column, ascending) = *order.read(cx);
        let mut entries = self.entries;
        let by_name =
            |a: &DirEntry, b: &DirEntry| a.name().to_lowercase().cmp(&b.name().to_lowercase());
        entries.sort_by(|a, b| {
            let chosen = match column {
                Column::Name => by_name(a, b),
                Column::Size => a.size().cmp(&b.size()),
                Column::Modified => a.modified().cmp(&b.modified()),
            };
            let chosen = if ascending { chosen } else { chosen.reverse() };
            b.is_folder()
                .cmp(&a.is_folder())
                .then(chosen)
                .then_with(|| by_name(a, b))
        });
        let entries: Rc<[DirEntry]> = entries.into();
        let theme = cx.theme();
        let colors = Palette::of(theme);
        let label = label_width();
        let (size_width, date_width) = (label * 0.5, label * 0.75);
        let now = super::format::now();
        let header = |label: &'static str, this: Column| {
            let order = order.clone();
            div()
                .id((self.id.clone(), label))
                .flex()
                .items_center()
                .gap_1()
                .cursor_pointer()
                .hover(|style| style.text_color(colors.fg))
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, _, cx| {
                    order.update(cx, |order, cx| {
                        *order = if order.0 == this {
                            (this, !order.1)
                        } else {
                            (this, true)
                        };
                        cx.notify();
                    })
                })
                .child(label)
                .when(column == this, |header| {
                    header.child(
                        Icon::new(if ascending {
                            IconName::ArrowUpNarrowWide
                        } else {
                            IconName::ArrowDownWideNarrow
                        })
                        .with_size(IconSize::Xs)
                        .text_color(colors.fg_muted),
                    )
                })
        };
        let heading = div()
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_1p5()
            .border_b_1()
            .border_color(colors.border)
            .text_xs()
            .text_color(colors.fg_muted)
            .child(
                div()
                    .debug_selector(|| "listing-name".into())
                    .flex_1()
                    .child(header("Name", Column::Name)),
            )
            .child(
                div()
                    .w(size_width)
                    .flex()
                    .justify_end()
                    .child(header("Size", Column::Size)),
            )
            .child(
                div()
                    .w(date_width)
                    .flex()
                    .justify_end()
                    .child(header("Modified", Column::Modified)),
            );
        let listing = entries.iter().enumerate().fold(
            SelectableList::new((self.id.clone(), "entries"))
                .selected(picked_key.read(cx).value.clone()),
            |list, (ix, entry)| {
                let size = entry
                    .size()
                    .map(|bytes| super::format::file_size(bytes, false))
                    .unwrap_or_else(|| "—".into());
                let cells = div()
                    .flex()
                    .gap_3()
                    .child(
                        super::text::tabular(div())
                            .w(size_width)
                            .flex()
                            .justify_end()
                            .child(size),
                    )
                    .child(
                        div()
                            .w(date_width)
                            .flex()
                            .justify_end()
                            .child(super::format::relative(entry.modified(), now)),
                    );
                let item = ListItem::new(
                    (self.id.clone(), format!("entry-{ix}")),
                    entry.name().clone(),
                )
                .leading(
                    Icon::new(if entry.is_folder() {
                        IconName::Folder
                    } else {
                        file_icon(entry.name(), cx)
                    })
                    .with_size(IconSize::Md)
                    .text_color(colors.fg_muted),
                )
                .trailing(cells);
                list.row(entry.name().clone(), item)
            },
        );
        let (store, shown, on_open) = (picked_key, entries, self.on_open);
        let on_select = self.on_select;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(path_bar(
                (self.id.clone(), "path"),
                &self.path,
                self.on_climb,
            ))
            .child(
                super::scroll::on_axis(div().id((self.id.clone(), "sideways")).overflow_x_scroll())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(label * 3.25)
                            .child(heading)
                            .child(
                                listing
                                    .on_change(move |keys, window, cx| {
                                        let Some(name) = keys.first() else {
                                            return;
                                        };
                                        store.update(cx, |picked, cx| {
                                            picked.value = Some(name.clone());
                                            cx.notify();
                                        });
                                        if let Some(on_select) = &on_select {
                                            on_select(name, window, cx);
                                        }
                                    })
                                    .on_activate(move |name, window, cx| {
                                        let entry = shown
                                            .iter()
                                            .find(|entry| entry.name() == name)
                                            .expect("a listed entry");
                                        if let Some(on_open) = &on_open {
                                            on_open(entry, window, cx);
                                        }
                                    }),
                            ),
                    ),
            )
    }
}

/// A viewer's tree of archive entries: folders open to show their files, and
/// a file's activation is handed to the host.
#[derive(IntoElement)]
pub(crate) struct Tree {
    id: ElementId,
    nodes: Vec<TreeNode>,
    open: Vec<SharedString>,
    style: gpui::StyleRefinement,
    on_activate: Option<Rc<dyn Fn(&SharedString, &mut Window, &mut App)>>,
}

impl gpui::Styled for Tree {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl Tree {
    /// A tree under `id` of `nodes`.
    pub(crate) fn new(id: impl Into<ElementId>, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        Self {
            id: id.into(),
            nodes: nodes.into_iter().collect(),
            open: Vec::new(),
            style: gpui::StyleRefinement::default(),
            on_activate: None,
        }
    }

    /// Folders open at first draw.
    pub(crate) fn open(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.open = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Runs with the key of an activated file.
    pub(crate) fn on_activate(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_activate = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| self.open.clone());
        let tree_id = self.id.clone();
        let rows = draw_nodes(
            &self.nodes,
            0,
            &open,
            &tree_id,
            self.on_activate.clone(),
            cx,
        );
        super::scroll::on_axis(
            div()
                .id(self.id)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_0p5()
                .children(rows),
        )
    }
}

fn draw_nodes(
    nodes: &[TreeNode],
    depth: usize,
    open: &gpui::Entity<Vec<SharedString>>,
    tree_id: &ElementId,
    on_activate: Option<Rc<dyn Fn(&SharedString, &mut Window, &mut App)>>,
    cx: &App,
) -> Vec<impl IntoElement> {
    let theme = cx.theme();
    let colors = Palette::of(theme);
    nodes
        .iter()
        .map(|node| {
            let key = node.key().clone();
            let has_children = !node.child_nodes().is_empty();
            let is_open = open.read(cx).contains(&key);
            let toggle = open.clone();
            let toggle_key = key.clone();
            let activate = on_activate.clone();
            let active_key = key.clone();
            let children = if has_children && is_open {
                draw_nodes(
                    node.child_nodes(),
                    depth + 1,
                    open,
                    tree_id,
                    on_activate.clone(),
                    cx,
                )
                .into_iter()
                .map(|child| child.into_any_element())
                .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id((tree_id.clone(), key))
                        .role(Role::TreeItem)
                        .aria_label(node.label().clone())
                        .flex()
                        .items_center()
                        .gap_1()
                        .pl(rems_from_depth(depth))
                        .pr_2()
                        .py_1()
                        .rounded(theme.radius)
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.hover))
                        .on_click(move |_, window, cx| {
                            if has_children {
                                toggle.update(cx, |open, cx| {
                                    if let Some(at) = open.iter().position(|key| *key == toggle_key)
                                    {
                                        open.remove(at);
                                    } else {
                                        open.push(toggle_key.clone());
                                    }
                                    cx.notify();
                                });
                            } else if let Some(activate) = &activate {
                                activate(&active_key, window, cx);
                            }
                        })
                        .child(
                            Icon::new(if is_open && has_children {
                                IconName::ChevronDown
                            } else if has_children {
                                IconName::ChevronRight
                            } else if let Some(icon) = node.icon_name() {
                                icon
                            } else {
                                IconName::File
                            })
                            .with_size(IconSize::Xs)
                            .text_color(colors.fg_muted),
                        )
                        .child(div().text_sm().child(Ellipsis::new(node.label().clone())))
                        .children(node.note_text().map(|note| {
                            div()
                                .ml_auto()
                                .text_xs()
                                .text_color(colors.fg_muted)
                                .child(note.clone())
                        })),
                )
                .children(children)
        })
        .collect()
}

fn rems_from_depth(depth: usize) -> gpui::Rems {
    gpui::rems(0.5 + depth as f32)
}

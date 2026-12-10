//! Thin adapters that keep the file components' builder vocabulary while
//! drawing GPUI Kit's styled controls.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*,
};

use crate::{
    ActiveTheme as _, Disableable as _, Icon as ComponentIcon, Sizable as _, Size,
    button::{Button as ComponentButton, ButtonVariant as ComponentVariant, ButtonVariants as _},
    input::{Input, InputState},
};

use super::icon::IconName;

/// How much room a control takes.
/// The complete control scale, including sizes no current view uses.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ControlSize {
    /// 24 px tall at standard density.
    Sm,
    /// 28 px tall at standard density.
    #[default]
    Md,
    /// 32 px tall at standard density.
    Lg,
}

impl From<ControlSize> for Size {
    fn from(size: ControlSize) -> Self {
        match size {
            ControlSize::Sm => Size::Small,
            ControlSize::Md => Size::Medium,
            ControlSize::Lg => Size::Large,
        }
    }
}

/// The emphasis of a button.
/// The button vocabulary the file views use, including variants none of the
/// current views choose.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Outline,
    Ghost,
    Subtle,
    Success,
    Danger,
    Link,
}

impl From<ButtonVariant> for ComponentVariant {
    fn from(variant: ButtonVariant) -> Self {
        match variant {
            ButtonVariant::Primary => ComponentVariant::Primary,
            ButtonVariant::Secondary => ComponentVariant::Default,
            ButtonVariant::Outline => ComponentVariant::Default,
            ButtonVariant::Ghost => ComponentVariant::Ghost,
            ButtonVariant::Subtle => ComponentVariant::Ghost,
            ButtonVariant::Success => ComponentVariant::Success,
            ButtonVariant::Danger => ComponentVariant::Danger,
            ButtonVariant::Link => ComponentVariant::Link,
        }
    }
}

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A labeled button that asks its host to run an action.
#[derive(IntoElement)]
pub(crate) struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    on_click: Option<Click>,
}

impl Button {
    pub(crate) fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::default(),
            size: ControlSize::default(),
            disabled: false,
            on_click: None,
        }
    }

    pub(crate) fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub(crate) fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ComponentButton::new(self.id)
            .label(self.label)
            .with_variant(self.variant.into())
            .with_size(self.size)
            .disabled(self.disabled)
            .when_some(self.on_click, |button, on_click| {
                button.on_click(move |event, window, cx| on_click(event, window, cx))
            })
    }
}

/// An icon-only button with a tooltip and an accessible name.
#[derive(IntoElement)]
pub(crate) struct IconButton {
    id: ElementId,
    icon: IconName,
    variant: ButtonVariant,
    size: ControlSize,
    tooltip: Option<SharedString>,
    on_click: Option<Click>,
}

impl IconButton {
    pub(crate) fn new(id: impl Into<ElementId>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            icon,
            variant: ButtonVariant::default(),
            size: ControlSize::default(),
            tooltip: None,
            on_click: None,
        }
    }

    pub(crate) fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub(crate) fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub(crate) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let icon = ComponentIcon::new(self.icon);
        let button = ComponentButton::new(self.id)
            .icon(icon)
            .with_variant(self.variant.into())
            .with_size(self.size)
            .when_some(self.tooltip, |button, tip| button.tooltip(tip));
        button.when_some(self.on_click, |button, on_click| {
            button.on_click(move |event, window, cx| on_click(event, window, cx))
        })
    }
}

/// A row of named choices, one of which is selected.
#[derive(IntoElement)]
pub(crate) struct SegmentedControl {
    id: ElementId,
    segments: Vec<(SharedString, SharedString, Option<IconName>)>,
    selected: SharedString,
    size: ControlSize,
    on_change: Option<Rc<dyn Fn(&SharedString, &mut Window, &mut App)>>,
}

impl SegmentedControl {
    pub(crate) fn new(id: impl Into<ElementId>, selected: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            segments: Vec::new(),
            selected: selected.into(),
            size: ControlSize::default(),
            on_change: None,
        }
    }

    pub(crate) fn segment(
        mut self,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Option<IconName>,
    ) -> Self {
        self.segments.push((value.into(), label.into(), icon));
        self
    }

    pub(crate) fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut row = div().id(self.id.clone()).flex().items_center().gap_1();
        for (value, label, icon) in self.segments {
            let selected = value == self.selected;
            let mut button = ComponentButton::new((self.id.clone(), value.clone()));
            if let Some(icon) = icon {
                button = button.icon(ComponentIcon::new(icon));
            }
            button = button
                .label(label)
                .with_variant(if selected {
                    ComponentVariant::Secondary
                } else {
                    ComponentVariant::Ghost
                })
                .with_size(self.size);
            if let Some(on_change) = &self.on_change {
                let on_change = on_change.clone();
                button = button.on_click(move |_, window, cx| on_change(&value, window, cx));
            }
            row = row.child(button);
        }
        row
    }
}

/// A host-owned, single-line text input.
pub(crate) type TextInput = InputState;

/// A search field bound to a host-owned text input.
#[derive(IntoElement)]
pub(crate) struct SearchInput {
    id: ElementId,
    state: gpui::Entity<TextInput>,
}

impl SearchInput {
    pub(crate) fn new(id: impl Into<ElementId>, state: &gpui::Entity<TextInput>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
        }
    }
}

impl RenderOnce for SearchInput {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().id(self.id).child(Input::new(&self.state))
    }
}

/// A progress bar at `value` in 0..=1.
#[derive(IntoElement)]
pub(crate) struct ProgressBar {
    id: ElementId,
    value: f32,
}

impl ProgressBar {
    pub(crate) fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: value.clamp(0.0, 1.0),
        }
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::progress::Progress::new(self.id)
            .value(self.value)
            .color(cx.theme().primary)
    }
}

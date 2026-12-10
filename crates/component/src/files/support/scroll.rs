//! Scrolling, measuring and focus helpers shared by the file views.

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, Entity, FocusHandle, IntoElement, Pixels, ScrollHandle, Styled as _,
    Window, canvas, div, prelude::*,
};

use super::measures::Palette;

pub(crate) type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// Keeps a scroll box's wheel to the axes it scrolls.
pub(crate) fn on_axis<E: Styled>(mut element: E) -> E {
    element.style().restrict_scroll_to_axis = Some(true);
    element
}

/// Columns for `width`, each at least `min`, `gap` apart.
pub(crate) fn columns_for(width: Pixels, min: Pixels, gap: Pixels) -> u16 {
    let fit = ((width + gap) / (min + gap)).floor();
    fit.clamp(1.0, f32::from(u16::MAX)) as u16
}

/// A focus handle kept for `id`, a Tab stop while enabled.
pub(crate) fn tab_stop(
    id: ElementId,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
        .tab_stop(enabled)
}

/// Turns the border focus-colored while focused. Give the element a 1px border.
pub(crate) trait FocusRing: InteractiveElement + Sized {
    fn focus_ring(self, cx: &App) -> Self {
        use crate::ActiveTheme as _;
        let ring = cx.theme().ring;
        self.focus(move |style| style.border_color(ring))
    }
}

impl<E: InteractiveElement> FocusRing for E {}

/// Local state that restarts from its seed whenever the owner passes a new one.
pub(crate) struct Seeded<T> {
    seed: T,
    pub(crate) value: T,
}

/// Reads seeded local state under `id`.
pub(crate) fn use_seeded<T: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    seed: T,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Seeded<T>> {
    let state = window.use_keyed_state(id, cx, |_, _| Seeded {
        seed: seed.clone(),
        value: seed.clone(),
    });
    if state.read(cx).seed != seed {
        state.update(cx, |state, _| {
            state.value = seed.clone();
            state.seed = seed;
        });
    }
    state
}

/// Scrolls child `ix` of `handle`'s box into view once, then runs `done`.
pub(crate) fn revealer(handle: &ScrollHandle, ix: usize, done: Run) -> impl IntoElement {
    let handle = handle.clone();
    canvas(
        move |_, window, cx| {
            handle.scroll_to_item(ix);
            window.request_animation_frame();
            done(window, cx);
        },
        |_, _, _, _| {},
    )
    .absolute()
}

/// The row a list scrolls into view: `at` while `shown` and not yet revealed.
pub(crate) fn reveal<T: 'static>(
    state: &Entity<T>,
    revealed: fn(&mut T) -> &mut Option<usize>,
    shown: bool,
    at: usize,
    cx: &mut App,
) -> Option<(usize, Run)> {
    let last = state.update(cx, |state, _| {
        let last = revealed(state);
        if !shown {
            *last = None;
        }
        *last
    });
    (shown && last != Some(at)).then(|| {
        let state = state.clone();
        let mark: Run =
            Rc::new(move |_, cx| state.update(cx, |state, _| *revealed(state) = Some(at)));
        (at, mark)
    })
}

/// A host's width over height, fail-fast when it is not positive.
pub(crate) fn checked_ratio(ratio: f32) -> f32 {
    assert!(
        ratio.is_finite() && ratio > 0.0,
        "a picture ratio of {ratio}"
    );
    ratio
}

/// A box in a picture's shape at the width it is given, sunken until the
/// picture draws.
pub(crate) fn framed(ratio: f32, colors: &Palette) -> Div {
    let mut frame = div()
        .relative()
        .w_full()
        .overflow_hidden()
        .bg(colors.sunken);
    frame.style().aspect_ratio = Some(ratio);
    frame
}

//! Single-line text helpers for dense file views.

use std::sync::Arc;

use gpui::{
    App, ElementId, FontFeatures, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, canvas, div,
};

/// Line height for the two-line tile names and text previews.
pub(crate) const LEADING: f32 = 1.4;

/// Tabular numerals, so byte counts line up in columns.
pub(crate) fn tabular<E: Styled>(mut element: E) -> E {
    let features = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
    element.text_style().font_features = Some(features);
    element
}

fn shape_width(text: &str, window: &mut Window) -> Pixels {
    let style = window.text_style();
    let run = style.to_run(text.len());
    let size = style.font_size.to_pixels(window.rem_size());
    window
        .text_system()
        .shape_line(SharedString::from(text.to_string()), size, &[run], None)
        .width
}

fn elide(chars: &[char], kept: usize) -> String {
    let head = kept.div_ceil(2);
    let tail = kept / 2;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

fn fit_middle(text: &str, width: Pixels, window: &mut Window) -> String {
    if shape_width(text, window) <= width {
        return text.to_string();
    }
    if shape_width("…", window) > width {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0, chars.len());
    while low < high {
        let mid = (low + high).div_ceil(2);
        if shape_width(&elide(&chars, mid), window) <= width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    elide(&chars, low)
}

/// One line in the surrounding text style, cut at the end when its box is too
/// narrow.
#[derive(IntoElement)]
pub(crate) struct Ellipsis {
    text: SharedString,
}

impl Ellipsis {
    pub(crate) fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for Ellipsis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .child(self.text)
    }
}

/// One line in the surrounding text style, cut in the middle when its box is
/// too narrow, so both ends of a path or file name stay visible.
#[derive(IntoElement)]
pub(crate) struct MiddleEllipsis {
    id: ElementId,
    text: SharedString,
}

impl MiddleEllipsis {
    pub(crate) fn new(text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        Self {
            id: ElementId::Name(format!("middle-ellipsis-{text}").into()),
            text,
        }
    }
}

#[derive(Clone)]
struct Cut {
    width: Pixels,
    shown: SharedString,
}

impl RenderOnce for MiddleEllipsis {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let state = window.use_keyed_state(id, cx, |_, _| Cut {
            width: Pixels::ZERO,
            shown: self.text.clone(),
        });
        let measured = self.text.clone();
        let cut = state.clone();
        let shown = state.read(cx).shown.clone();
        div()
            .relative()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if bounds.size.width <= Pixels::ZERO {
                            return;
                        }
                        if cut.read(cx).width == bounds.size.width {
                            return;
                        }
                        let text = fit_middle(&measured, bounds.size.width, window);
                        cut.update(cx, |cut, cx| {
                            cut.width = bounds.size.width;
                            cut.shown = text.into();
                            cx.notify();
                        });
                        window.request_animation_frame();
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(shown)
    }
}

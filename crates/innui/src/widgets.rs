use gpui::{
    AnimationExt, BoxShadow, Corners, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Pixels, SharedString, Stateful, Styled, Svg, canvas, div, prelude::FluentBuilder, px, svg,
};

use crate::{color::Color, motion, theme::Theme};

pub fn window_clip(radius: f32, end: bool) -> impl IntoElement {
    canvas(|_, _, _| {}, move |bounds, _, window, _| {
        let corners = Corners::all(px(radius));
        if end { window.paint_circular_clip_end(bounds, corners) } else { window.paint_circular_clip_start(bounds, corners) }
    })
    .absolute()
    .inset_0()
}

/// Shadows for the rounded shape this fills, drawn only outside it like CSS box shadows, so they
/// don't show through a translucent background.
pub fn outer_shadow(shadows: Vec<BoxShadow>, radius: f32) -> impl IntoElement {
    let corners = Corners::all(px(radius));
    let edge = move |end: bool| {
        canvas(|_, _, _| {}, move |bounds, _, window, _| {
            if end {
                window.paint_rounded_cutout_end(bounds, corners)
            } else {
                window.paint_rounded_cutout_start(bounds, corners)
            }
        })
        .absolute()
        .inset_0()
    };
    div()
        .absolute()
        .inset_0()
        .child(edge(false))
        .child(div().absolute().inset_0().rounded(px(radius)).shadow(shadows))
        .child(edge(true))
}

pub fn backdrop_blur(radius: f32, fade: f32, corners: Corners<Pixels>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            window.paint_backdrop_blur(bounds, corners, px(radius), px(fade))
        },
    )
    .size_full()
}

pub fn icon(name: &str) -> Svg {
    svg().path(SharedString::from(format!("icons/fa/{name}.svg")))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Primary,
    Tinted(Color),
    Secondary,
    Ghost,
    Outline,
    Destructive,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Small,
    Default,
    Large,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: Variant,
    size: Size,
    theme: &Theme,
) -> Stateful<gpui::Div> {
    let label: SharedString = label.into();
    let (height, pad, text) = match size {
        Size::Small => (32., 12., 14.),
        Size::Default => (36., 16., 14.),
        Size::Large => (44., 24., 16.),
    };
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .h(px(height))
        .px(px(pad))
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_full()
        .text_size(px(text))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .when(!label.is_empty(), |el| el.child(label));
    let primary = theme.primary;
    let raised = theme.raised;
    let line = theme.line;
    match variant {
        Variant::Primary => base
            .bg(primary)
            .text_color(Color::WHITE)
            .hover(move |s| s.bg(primary.alpha(0.85))),
        Variant::Tinted(hue) => base
            .bg(hue)
            .text_color(Color::WHITE)
            .hover(move |s| s.bg(hue.mix_oklch(85.0, Color::WHITE))),
        Variant::Secondary => base
            .bg(raised)
            .text_color(theme.foreground)
            .hover(move |s| s.bg(line)),
        Variant::Ghost => base
            .text_color(theme.foreground)
            .hover(move |s| s.bg(raised)),
        Variant::Outline => base
            .border_1()
            .border_color(theme.border)
            .text_color(theme.foreground)
            .hover(move |s| s.bg(raised)),
        Variant::Destructive => {
            let red = theme.destructive;
            let (rest, over) = if theme.dark { (0.2, 0.3) } else { (0.1, 0.2) };
            base.bg(red.alpha(rest))
                .text_color(red)
                .hover(move |s| s.bg(red.alpha(over)))
        }
    }
}

pub fn icon_button(id: impl Into<ElementId>, glyph: &str, theme: &Theme) -> Stateful<gpui::Div> {
    button(id, "", Variant::Ghost, Size::Default, theme)
        .w(px(36.))
        .px_0()
        .child(icon(glyph).size(px(14.)).text_color(theme.foreground))
}

pub use crate::input::TextInput;

pub fn switch(
    id: impl Into<ElementId>,
    on: bool,
    disabled: bool,
    theme: &Theme,
) -> Stateful<gpui::Div> {
    let primary = theme.primary;
    let knob = match (theme.dark, on) {
        (true, true) => Color::WHITE,
        (true, false) => theme.mist,
        (false, _) => theme.background,
    };
    div()
        .id(id)
        .flex_none()
        .w_8()
        .h(px(18.4))
        .rounded_full()
        .bg(theme.line)
        .when(disabled, |el| el.opacity(0.5))
        .when(!disabled, |el| el.cursor_pointer())
        .child(div().size_full().relative().with_spring("switch", motion::snappy().to(on), move |el, phase| {
            let t = phase.0.clamp(0.0, 1.0);
            el.child(div().absolute().inset_0().rounded_full().bg(primary).opacity(t))
                .child(div().absolute().top(px(1.2)).left(px(1.0 + 14.0 * phase.0)).size_4().rounded_full().bg(knob))
        }))
}

pub fn checkbox(
    id: impl Into<ElementId>,
    on: bool,
    color: Color,
    theme: &Theme,
) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .size_4()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .cursor_pointer()
        .when(on, |el| {
            el.bg(color)
                .border_color(color)
                .child(icon("check").size(px(10.)).text_color(Color::WHITE))
        })
        .when(!on, |el| {
            el.border_color(theme.foreground.alpha(0.3))
                .bg(theme.field)
        })
}

pub trait Disable: Sized + FluentBuilder + Styled {
    fn disabled(self, disabled: bool) -> Self {
        self.when(disabled, |el| el.opacity(0.5).cursor_default())
    }
}

impl<T: FluentBuilder + Styled> Disable for T {}

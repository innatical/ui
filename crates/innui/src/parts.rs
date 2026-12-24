use std::sync::Arc;

use gpui::{
    AnimationExt, AnyElement, App, Bounds, ElementId, FontFeatures, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, canvas,
    div, fill, point, prelude::FluentBuilder, px, relative, size,
};

use crate::{DISPLAY, color::Color, motion, theme::Theme, widgets::icon};

pub fn tabular() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

pub fn display(size: f32, line: f32) -> gpui::Div {
    div()
        .font_family(DISPLAY)
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_size(px(size))
        .line_height(px(line))
}

pub fn label(text: impl Into<SharedString>, theme: &Theme) -> impl IntoElement {
    div()
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.mist)
        .child(text.into())
}

pub fn big(text: impl Into<SharedString>) -> impl IntoElement {
    display(60., 60.)
        .font_features(tabular())
        .child(text.into())
}

pub fn section(
    title: impl Into<SharedString>,
    action: Option<AnyElement>,
    body: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title.into()),
                )
                .children(action),
        )
        .child(body)
}

pub fn facts(rows: Vec<(&'static str, String)>, theme: &Theme) -> impl IntoElement {
    let mut names = div().flex().flex_col().gap(px(10.)).flex_none();
    let mut values = div().flex().flex_col().gap(px(10.)).min_w_0().flex_1();
    for (name, value) in rows {
        names = names.child(div().text_color(theme.mist).child(name));
        values = values.child(div().font_features(tabular()).child(value));
    }
    div().flex().gap_x_10().child(names).child(values)
}

pub fn meter(
    id: impl Into<ElementId>,
    percent: f64,
    height: f32,
    theme: &Theme,
) -> impl IntoElement {
    let fraction = (percent / 100.0).clamp(0.0, 1.0) as f32;
    div()
        .id(id)
        .h(px(height))
        .w_full()
        .rounded_full()
        .overflow_hidden()
        .bg(theme.foreground.alpha(0.1))
        .child(div().h_full().rounded_full().bg(theme.primary).with_spring(
            "fill",
            motion::smooth().to(fraction),
            |el, f| el.w(relative(f.clamp(0.0, 1.0))),
        ))
}

/// Text standing in for something that is still loading.
pub fn pending(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    theme: &Theme,
) -> AnyElement {
    div()
        .id(id)
        .text_color(theme.mist)
        .child(text.into())
        .with_animation("pulse", motion::pulse(), |el, t| el.opacity(t))
        .into_any_element()
}

pub fn swatch(color: Color) -> impl IntoElement {
    div().w_3().h(px(2.)).flex_none().rounded_full().bg(color)
}

pub fn problem(text: impl Into<SharedString>, theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .px_4()
        .py_3()
        .rounded_2xl()
        .bg(theme.destructive.alpha(0.1))
        .text_color(theme.destructive)
        .text_size(px(14.))
        .child(
            icon("triangle-exclamation")
                .size(px(14.))
                .mt(px(2.))
                .flex_none()
                .text_color(theme.destructive),
        )
        .child(div().min_w_0().child(text.into()))
}

pub fn segments(theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .gap(px(2.))
        .p(px(2.))
        .rounded_full()
        .bg(theme.foreground.alpha(0.05))
}

pub fn segment(
    id: impl Into<ElementId>,
    on: bool,
    enabled: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let foreground = theme.foreground;
    let primary = theme.primary;
    let hover = theme.hover;
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_full()
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .when(on, |el| el.bg(primary).text_color(Color::WHITE))
        .when(!on, |el| el.text_color(theme.mist))
        .when(enabled, |el| {
            el.cursor_pointer().hover(move |s| {
                if on {
                    s.bg(primary.alpha(0.85))
                } else {
                    s.text_color(foreground).bg(hover)
                }
            })
        })
}

pub fn day_picker(
    id: &'static str,
    days: u8,
    enabled: bool,
    theme: &Theme,
    on_change: impl Fn(u8, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    const NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let foreground = theme.foreground;
    let primary = theme.primary;
    let (card, card_hover) = (theme.card, theme.card_hover);
    let mut row = div().id(id).flex().flex_wrap().gap_2();
    for (i, name) in NAMES.iter().enumerate() {
        let on = days & (1 << i) != 0;
        let on_change = on_change.clone();
        row = row.child(
            div()
                .id(ElementId::Name(format!("{id}-{i}").into()))
                .size(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .when(on, |el| el.bg(primary).text_color(Color::WHITE))
                .when(!on, |el| {
                    el.bg(card).text_color(theme.mist)
                })
                .when(enabled, |el| {
                    el.cursor_pointer()
                        .hover(move |s| {
                            if on {
                                s.bg(primary.alpha(0.85))
                            } else {
                                s.bg(card_hover).text_color(foreground)
                            }
                        })
                        .on_click(move |_, window, cx| on_change(days ^ (1 << i), window, cx))
                })
                .child(*name),
        );
    }
    row
}

pub fn pills<T: Copy + PartialEq + 'static>(
    id: &'static str,
    value: T,
    options: &[(T, &'static str)],
    theme: &Theme,
    on_change: impl Fn(T, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let mut row = segments(theme).id(id).w_auto();
    for (option, text) in options.iter().copied() {
        let on_change = on_change.clone();
        row = row.child(
            segment(ElementId::Name(text.into()), option == value, true, theme)
                .on_click(move |_, window, cx| on_change(option, window, cx))
                .child(text),
        );
    }
    row
}

pub fn link(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let primary = theme.primary;
    div()
        .id(id)
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(primary)
        .cursor_pointer()
        .child(text.into())
}

pub fn recovery_words(key: &str, theme: &Theme) -> impl IntoElement + use<> {
    let words = key.split('-').enumerate().map(|(index, word)| {
        div()
            .flex()
            .items_baseline()
            .gap_2()
            .px_3()
            .py_3()
            .rounded(px(12.))
            .bg(theme.raised)
            .child(
                div()
                    .w(px(14.))
                    .text_size(px(12.))
                    .font_features(tabular())
                    .text_color(theme.mist)
                    .child((index + 1).to_string()),
            )
            .child(word.to_owned())
    });
    div()
        .grid()
        .grid_cols(4)
        .gap_2()
        .text_size(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .children(words)
}

pub fn qr(text: &str, side: f32, theme: &Theme) -> AnyElement {
    let frame = div()
        .flex_none()
        .size(px(side))
        .rounded(px(16.))
        .overflow_hidden()
        .bg(theme.raised);
    let Ok(code) = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M) else {
        return frame.into_any_element();
    };
    let width = code.width();
    let colors = code.to_colors();
    let border = 3;
    let modules = (width + border * 2) as f32;
    let (ink, ground) = (theme.foreground, theme.raised);
    let in_eye =
        move |x: usize, y: usize| (x < 7 || x >= width - 7) && y < 7 || x < 7 && y >= width - 7;
    frame
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let cell = bounds.size.width / modules;
                    let at = |x: f32, y: f32| {
                        point(bounds.origin.x + cell * x, bounds.origin.y + cell * y)
                    };
                    let square = |x: f32, y: f32, side: f32| {
                        Bounds::new(at(x, y), size(cell * side, cell * side))
                    };
                    for (index, color) in colors.iter().enumerate() {
                        let (x, y) = (index % width, index / width);
                        if *color != qrcode::Color::Dark || in_eye(x, y) {
                            continue;
                        }
                        let (x, y) = ((x + border) as f32 + 0.08, (y + border) as f32 + 0.08);
                        window.paint_quad(fill(square(x, y, 0.84), ink).corner_radii(cell * 0.42));
                    }
                    for (x, y) in [(0, 0), (width - 7, 0), (0, width - 7)] {
                        let (x, y) = ((x + border) as f32, (y + border) as f32);
                        window.paint_quad(fill(square(x, y, 7.), ink).corner_radii(cell * 2.2));
                        window.paint_quad(
                            fill(square(x + 1., y + 1., 5.), ground).corner_radii(cell * 1.4),
                        );
                        window.paint_quad(
                            fill(square(x + 2., y + 2., 3.), ink).corner_radii(cell * 1.),
                        );
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

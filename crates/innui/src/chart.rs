use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    AnimationExt, AnyElement, App, Bounds, ElementId, FontFeatures, FontWeight, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Pixels, StatefulInteractiveElement, Styled, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder, px, relative,
};

use crate::{color::Color, motion, theme::Theme};

pub struct Series {
    pub name: &'static str,
    pub values: Vec<f64>,
    pub color: Color,
}

pub struct Chart {
    pub id: &'static str,
    pub times: Vec<f64>,
    pub series: Vec<Series>,
    pub step: f64,
    pub max: Option<f64>,
    pub floor: f64,
    pub large: bool,
    pub format: fn(f64) -> String,
}

pub type OnHover = Rc<dyn Fn(Option<usize>, &mut App)>;

fn tabular() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

fn clock(at: f64, day: bool) -> String {
    let Ok(stamp) = jiff::Timestamp::from_millisecond(at as i64) else {
        return String::new();
    };
    let zoned = stamp.to_zoned(jiff::tz::TimeZone::system());
    zoned
        .strftime(if day { crate::format::time() } else { crate::format::time_seconds() })
        .to_string()
}

fn ago(ms: f64) -> String {
    let minutes = (ms / 60_000.0).round() as i64;
    if minutes < 1 {
        return "now".into();
    }
    if minutes < 60 {
        return format!("{minutes} min ago");
    }
    format!("{} hr ago", (minutes as f64 / 60.0).round() as i64)
}

fn now_ms() -> f64 {
    jiff::Timestamp::now().as_millisecond() as f64
}

impl Chart {
    fn top(&self) -> f64 {
        let peak = self
            .series
            .iter()
            .flat_map(|s| s.values.iter().copied())
            .fold(self.floor, f64::max);
        self.max.unwrap_or(peak * 1.15).max(f64::MIN_POSITIVE)
    }

    pub fn render(self, hover: Option<usize>, on_hover: OnHover, theme: &Theme) -> AnyElement {
        let height = if self.large { 208.0 } else { 80.0 };
        if self.times.len() < 2 {
            return div()
                .flex()
                .h(px(height))
                .items_center()
                .justify_center()
                .text_size(px(14.))
                .text_color(theme.mist)
                .child("Gathering readings…")
                .into_any_element();
        }
        let theme = *theme;
        let top = self.top();
        let first = self.times[0];
        let last = *self.times.last().unwrap();
        let span = (last - first).max(1.0);
        let day = span > 2.0 * 3600_000.0;
        let hover = hover.filter(|i| *i < self.times.len());
        let frac_x = |i: usize| ((self.times[i] - first) / span) as f32;
        let frac_y =
            |v: f64| 1.0 - ((v.clamp(0.0, top) / top) as f32 * (height - 4.0) + 2.0) / height;
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));

        let mut overlay: Vec<AnyElement> = Vec::new();
        if self.large {
            overlay.push(
                div()
                    .absolute()
                    .top(px(-8.))
                    .left_0()
                    .px_1()
                    .rounded_sm()
                    .bg(theme.panel.alpha(0.8))
                    .text_size(px(12.))
                    .text_color(theme.mist)
                    .font_features(tabular())
                    .child((self.format)(top))
                    .into_any_element(),
            );
        }
        if let Some(i) = hover {
            for s in &self.series {
                overlay.push(
                    div()
                        .absolute()
                        .left(relative(frac_x(i)))
                        .top(relative(frac_y(s.values[i])))
                        .ml(px(-5.))
                        .mt(px(-5.))
                        .size(px(10.))
                        .rounded_full()
                        .border_2()
                        .border_color(theme.background)
                        .bg(s.color)
                        .into_any_element(),
                );
            }
            let multi = self.series.len() > 1;
            let mut tip = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .px_3()
                .py(px(6.))
                .rounded_xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .shadow_sm()
                .text_size(px(14.))
                .whitespace_nowrap();
            for s in &self.series {
                tip = tip.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .when(multi, |el| {
                            el.child(div().w_3().h(px(2.)).rounded_full().bg(s.color))
                                .child(div().text_color(theme.mist).child(s.name))
                        })
                        .child(
                            div()
                                .ml_auto()
                                .font_weight(FontWeight::MEDIUM)
                                .font_features(tabular())
                                .child((self.format)(s.values[i])),
                        ),
                );
            }
            tip = tip.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.mist)
                    .child(clock(self.times[i], day)),
            );
            let at = frac_x(i).clamp(0.15, 0.85);
            overlay.push(
                div()
                    .absolute()
                    .bottom(relative(1.))
                    .mb_2()
                    .left(relative(at))
                    .child(div().relative().left(relative(-0.5)).child(tip))
                    .into_any_element(),
            );
        }

        let times = self.times.clone();
        let series = self.series;
        let step = self.step;
        let store = bounds.clone();
        let picture = canvas(
            move |b, _, _| store.set(b),
            move |b, _, window, _| {
                let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
                let origin = b.origin;
                let x = |at: f64| origin.x + px(((at - first) / span) as f32 * w);
                let y =
                    |v: f64| origin.y + px(h - (v.clamp(0.0, top) / top) as f32 * (h - 4.0) - 2.0);
                let gap = step * 3000.0;
                let mut dashed = PathBuilder::stroke(px(1.)).dash_array(&[px(3.), px(4.)]);
                dashed.move_to(point(origin.x, origin.y + px(2.)));
                dashed.line_to(point(origin.x + px(w), origin.y + px(2.)));
                if let Ok(path) = dashed.build() {
                    window.paint_path(path, theme.foreground.alpha(0.1));
                }
                let mut base = PathBuilder::stroke(px(1.));
                base.move_to(point(origin.x, origin.y + px(h)));
                base.line_to(point(origin.x + px(w), origin.y + px(h)));
                if let Ok(path) = base.build() {
                    window.paint_path(path, theme.foreground.alpha(0.15));
                }
                if series.len() == 1 {
                    let mut fill = PathBuilder::fill();
                    fill.move_to(point(x(times[0]), origin.y + px(h)));
                    for (i, v) in series[0].values.iter().enumerate() {
                        fill.line_to(point(x(times[i]), y(*v)));
                    }
                    fill.line_to(point(x(last), origin.y + px(h)));
                    if let Ok(path) = fill.build() {
                        let color = series[0].color;
                        window.paint_path(
                            path,
                            linear_gradient(
                                180.,
                                linear_color_stop(color.alpha(0.2), 0.),
                                linear_color_stop(color.alpha(0.), 1.),
                            ),
                        );
                    }
                }
                for s in &series {
                    let mut line = PathBuilder::stroke(px(2.));
                    for (i, v) in s.values.iter().enumerate() {
                        let at = point(x(times[i]), y(*v));
                        if i == 0 || times[i] - times[i - 1] > gap {
                            line.move_to(at)
                        } else {
                            line.line_to(at)
                        }
                    }
                    if let Ok(path) = line.build() {
                        window.paint_path(path, s.color);
                    }
                }
                if let Some(i) = hover {
                    let mut cursor = PathBuilder::stroke(px(1.));
                    cursor.move_to(point(x(times[i]), origin.y));
                    cursor.line_to(point(x(times[i]), origin.y + px(h)));
                    if let Ok(path) = cursor.build() {
                        window.paint_path(path, theme.mist);
                    }
                }
            },
        )
        .size_full();

        let times = self.times;
        let leave = on_hover.clone();
        let area = div()
            .id(ElementId::Name(self.id.into()))
            .relative()
            .w_full()
            .h(px(height))
            .on_mouse_move(move |event, _, cx| {
                let b = bounds.get();
                let width = f32::from(b.size.width);
                if width <= 0.0 {
                    return;
                }
                let at = first + (f32::from(event.position.x - b.origin.x) / width) as f64 * span;
                let best = (0..times.len())
                    .min_by(|a, b| (times[*a] - at).abs().total_cmp(&(times[*b] - at).abs()));
                if best != hover {
                    on_hover(best, cx);
                }
            })
            .on_hover(move |inside, _, cx| {
                if !inside {
                    leave(None, cx);
                }
            })
            .child(picture)
            .children(overlay);

        let column = div().flex().flex_col().gap(px(6.)).child(area);
        if self.large {
            column
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(12.))
                        .text_color(theme.mist)
                        .font_features(tabular())
                        .child(ago(now_ms() - first))
                        .child("now"),
                )
                .into_any_element()
        } else {
            column.into_any_element()
        }
    }
}

pub fn sparkline(values: Vec<f64>, theme: &Theme) -> AnyElement {
    let (line_color, rule) = (theme.primary, theme.foreground.alpha(0.1));
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            let origin = b.origin;
            let mut dashed = PathBuilder::stroke(px(1.)).dash_array(&[px(3.), px(4.)]);
            dashed.move_to(point(origin.x, origin.y + px(2.)));
            dashed.line_to(point(origin.x + px(w), origin.y + px(2.)));
            if let Ok(path) = dashed.build() {
                window.paint_path(path, rule);
            }
            let mut base = PathBuilder::stroke(px(1.));
            base.move_to(point(origin.x, origin.y + px(h)));
            base.line_to(point(origin.x + px(w), origin.y + px(h)));
            if let Ok(path) = base.build() {
                window.paint_path(path, rule);
            }
            if values.len() < 2 {
                return;
            }
            let x = |i: usize| origin.x + px(i as f32 / (values.len() - 1) as f32 * w);
            let y =
                |v: f64| origin.y + px(h - (v.clamp(0.0, 100.0) / 100.0) as f32 * (h - 4.0) - 2.0);
            let mut fill = PathBuilder::fill();
            fill.move_to(point(x(0), origin.y + px(h)));
            for (i, v) in values.iter().enumerate() {
                fill.line_to(point(x(i), y(*v)));
            }
            fill.line_to(point(x(values.len() - 1), origin.y + px(h)));
            if let Ok(path) = fill.build() {
                window.paint_path(
                    path,
                    linear_gradient(
                        180.,
                        linear_color_stop(line_color.alpha(0.22), 0.),
                        linear_color_stop(line_color.alpha(0.), 1.),
                    ),
                );
            }
            let mut line = PathBuilder::stroke(px(2.));
            for (i, v) in values.iter().enumerate() {
                if i == 0 {
                    line.move_to(point(x(i), y(*v)))
                } else {
                    line.line_to(point(x(i), y(*v)))
                }
            }
            if let Ok(path) = line.build() {
                window.paint_path(path, line_color);
            }
        },
    )
    .size_full()
    .into_any_element()
}

pub fn dial(id: impl Into<ElementId>, value: f64, size: f32, text: f32, theme: &Theme) -> AnyElement {
    let (track, fill) = (theme.foreground.alpha(0.1), theme.primary);
    let target = (value.clamp(0., 100.) / 100.) as f32;
    let ring = move |share: f32| canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let side = f32::from(b.size.width);
            let scale = side / 80.;
            let center = point(b.origin.x + px(side / 2.), b.origin.y + px(side / 2.));
            let r = 33. * scale;
            let arc = |from: f32, to: f32| {
                let mut path = PathBuilder::stroke(px(7. * scale));
                let steps = ((to - from) * 96.).ceil().max(2.) as usize;
                for i in 0..=steps {
                    let t = from + (to - from) * i as f32 / steps as f32;
                    let angle = t * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    let at = point(
                        center.x + px(r * angle.cos()),
                        center.y + px(r * angle.sin()),
                    );
                    if i == 0 {
                        path.move_to(at)
                    } else {
                        path.line_to(at)
                    }
                }
                path.build().ok()
            };
            if let Some(path) = arc(0., 1.) {
                window.paint_path(path, track);
            }
            if share > 0.005 {
                if let Some(path) = arc(0., share) {
                    window.paint_path(path, fill);
                }
            }
        },
    )
    .absolute()
    .inset_0();
    div()
        .id(id)
        .relative()
        .flex_none()
        .size(px(size))
        .child(div().absolute().inset_0().with_spring("ring", motion::smooth().to(target), move |el, share| {
            el.child(ring(share.clamp(0.0, 1.0)))
        }))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .font_family(crate::DISPLAY)
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_size(px(text))
                .font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
                .child(format!("{}%", value.clamp(0., 100.).round() as i64)),
        )
        .into_any_element()
}

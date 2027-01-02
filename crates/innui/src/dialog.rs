use std::{rc::Rc, time::Duration};

use web_time::Instant;

use gpui::{
    AnyElement, AnyView, App, BoxShadow, Context, FontWeight, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled,
    WeakEntity, Window, div, prelude::FluentBuilder, px,
};

use crate::{
    DISPLAY,
    color::Color,
    motion::Tween,
    theme::Theme,
    widgets::{Disable, Size, Variant, button},
};

type Confirm = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
struct Open {
    variant: Variant,
    title: SharedString,
    description: SharedString,
    action: SharedString,
    confirm: Confirm,
}

pub struct Dialogs {
    open: Option<Open>,
    view: Option<AnyView>,
    /// What was shown last, kept while it fades out.
    last_open: Option<Open>,
    last_view: Option<AnyView>,
    fade: Tween<1>,
}

impl Default for Dialogs {
    fn default() -> Self {
        Self { open: None, view: None, last_open: None, last_view: None, fade: Tween::new([0.0]) }
    }
}

struct Host(WeakEntity<Dialogs>);

impl gpui::Global for Host {}

impl Dialogs {
    pub fn is_open(&self) -> bool {
        self.open.is_some() || self.view.is_some()
    }
}

pub fn register(dialogs: &gpui::Entity<Dialogs>, cx: &mut App) {
    cx.set_global(Host(dialogs.downgrade()));
}

pub fn confirm(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    action: impl Into<SharedString>,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
    cx: &mut App,
) {
    ask(
        title,
        description,
        action,
        Variant::Destructive,
        on_confirm,
        cx,
    );
}

pub fn ask(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    action: impl Into<SharedString>,
    variant: Variant,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
    cx: &mut App,
) {
    let Some(host) = cx.try_global::<Host>().map(|h| h.0.clone()) else {
        return;
    };
    let open = Open {
        variant,
        title: title.into(),
        description: description.into(),
        action: action.into(),
        confirm: Rc::new(on_confirm),
    };
    let _ = host.update(cx, |dialogs, cx| {
        dialogs.open = Some(open);
        cx.notify();
    });
}

pub fn confirm_button(
    id: impl Into<SharedString>,
    label: &'static str,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    disabled: bool,
    theme: &Theme,
    on_confirm: impl Fn(&mut gpui::App) + 'static,
) -> AnyElement {
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    let on_confirm = std::rc::Rc::new(on_confirm);
    button(id.into(), label, Variant::Ghost, Size::Small, theme)
        .text_color(theme.mist)
        .disabled(disabled)
        .when(!disabled, |el| {
            el.on_click(move |_, _, cx| {
                let on_confirm = on_confirm.clone();
                confirm(
                    title.clone(),
                    description.clone(),
                    label,
                    move |_, cx| on_confirm(cx),
                    cx,
                );
            })
        })
        .into_any_element()
}

pub fn show(view: impl Into<AnyView>, cx: &mut App) {
    let Some(host) = cx.try_global::<Host>().map(|h| h.0.clone()) else {
        return;
    };
    let view = view.into();
    let _ = host.update(cx, |dialogs, cx| {
        dialogs.view = Some(view);
        cx.notify();
    });
}

pub fn close(cx: &mut App) {
    let Some(host) = cx.try_global::<Host>().map(|h| h.0.clone()) else {
        return;
    };
    let _ = host.update(cx, |dialogs, cx| {
        dialogs.view = None;
        dialogs.open = None;
        cx.notify();
    });
}

pub fn card(width: f32, theme: &Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id("dialog-card")
        .flex()
        .flex_col()
        .gap_6()
        .w_full()
        .max_w(px(width))
        .max_h(gpui::relative(1.0))
        .overflow_y_scroll()
        .p_6()
        .rounded(px(32.))
        .border_1()
        .border_color(theme.border)
        .bg(if theme.dark { theme.sheet } else { theme.background })
        .shadow(vec![
            BoxShadow::new(
                px(0.),
                px(20.),
                Color::BLACK.alpha(if theme.dark { 0.6 } else { 0.25 }).into(),
            )
            .blur_radius(px(50.)),
        ])
        .text_color(theme.foreground)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

pub fn header(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    theme: &Theme,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .font_family(DISPLAY)
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_size(px(20.))
                .child(title.into()),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(theme.mist)
                .child(description.into()),
        )
}

pub fn footer(children: impl IntoIterator<Item = AnyElement>) -> impl IntoElement {
    div().flex().justify_end().gap_2().children(children)
}

fn scrim(cx: &mut Context<Dialogs>) -> gpui::Stateful<gpui::Div> {
    div()
        .id("dialog")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .bg(Color::BLACK.alpha(0.5))
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.open = None;
                this.view = None;
                cx.notify();
            }),
        )
}

impl Render for Dialogs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let visible = self.view.is_some() || self.open.is_some();
        if visible {
            self.last_view = self.view.clone();
            self.last_open = self.open.clone();
        }
        let duration = Duration::from_millis(if visible { 200 } else { 150 });
        self.fade.retarget([if visible { 1.0 } else { 0.0 }], now, duration);
        if cx.reduce_motion() {
            self.fade.jump([if visible { 1.0 } else { 0.0 }]);
        }
        if self.fade.moving(now) {
            window.request_animation_frame();
        }
        let [t] = self.fade.value(now);
        if !visible && t <= 0.001 {
            self.last_view = None;
            self.last_open = None;
            return div().into_any_element();
        }
        let shown = |content: AnyElement, cx: &mut Context<Self>| {
            scrim(cx)
                .opacity(t)
                .child(
                    div()
                        .relative()
                        .top(px(8.0 * (1.0 - t)))
                        .w_full()
                        .max_h_full()
                        .flex()
                        .justify_center()
                        .child(content),
                )
                .when(!visible, |el| el.child(div().absolute().inset_0().occlude()))
                .into_any_element()
        };
        if let Some(view) = self.last_view.clone() {
            return shown(view.into_any_element(), cx);
        }
        let Some(open) = self.last_open.clone() else {
            return div().into_any_element();
        };
        let theme = *cx.global::<Theme>();
        let confirm = open.confirm.clone();
        shown(
                card(480., &theme)
                    .child(header(open.title.clone(), open.description.clone(), &theme))
                    .child(footer([
                        button("cancel", "Cancel", Variant::Outline, Size::Default, &theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = None;
                                cx.notify();
                            }))
                            .into_any_element(),
                        button(
                            "confirm",
                            open.action.clone(),
                            open.variant,
                            Size::Default,
                            &theme,
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open = None;
                            cx.notify();
                            let confirm = confirm.clone();
                            window.defer(cx, move |window, cx| confirm(window, cx));
                        }))
                        .into_any_element(),
                    ]))
                    .into_any_element(),
            cx,
        )
    }
}

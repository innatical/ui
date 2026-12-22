use std::rc::Rc;

use gpui::{
    AnimationExt, AnyElement, App, Bounds, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point,
    SharedString, StatefulInteractiveElement, Styled, Window, anchored, canvas, deferred, div,
    prelude::FluentBuilder, px,
};

use crate::{motion, theme::Theme};

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub enum Item {
    Action {
        label: SharedString,
        shortcut: Option<SharedString>,
        destructive: bool,
        checked: Option<bool>,
        act: Act,
    },
    Separator,
}

pub fn item(label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Item {
    Item::Action {
        label: label.into(),
        shortcut: None,
        destructive: false,
        checked: None,
        act: Rc::new(act),
    }
}

impl Item {
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        if let Item::Action { shortcut, .. } = &mut self {
            *shortcut = Some(keys.into());
        }
        self
    }

    pub fn checked(mut self, on: bool) -> Self {
        if let Item::Action { checked, .. } = &mut self {
            *checked = Some(on);
        }
        self
    }

    pub fn destructive(mut self) -> Self {
        if let Item::Action { destructive, .. } = &mut self {
            *destructive = true;
        }
        self
    }
}

pub fn menu(
    at: Point<Pixels>,
    items: Vec<Item>,
    theme: &Theme,
    close: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    menu_reporting(at, items, theme, close, None)
}

/// A menu that also says where it's drawn, for windows that only take clicks where they're told to.
pub fn menu_reporting(
    at: Point<Pixels>,
    items: Vec<Item>,
    theme: &Theme,
    close: impl Fn(&mut Window, &mut App) + 'static,
    report: Option<Rc<dyn Fn(Bounds<Pixels>, &mut App)>>,
) -> AnyElement {
    let close: Act = Rc::new(close);
    let raised = theme.raised;
    let mut list = div()
        .id("context-menu")
        .occlude()
        .min_w(px(224.))
        .p_1()
        .flex()
        .flex_col()
        .rounded(px(18.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.panel)
        .shadow_lg()
        .text_color(theme.foreground)
        .text_size(px(14.))
        .on_mouse_down_out({
            let close = close.clone();
            move |_, window, cx| close(window, cx)
        })
        .children(report.map(|report| canvas(|_, _, _| {}, move |bounds, _, _, cx| report(bounds, cx)).absolute().inset_0()));
    for (i, entry) in items.into_iter().enumerate() {
        list = match entry {
            Item::Separator => list.child(div().my_1().mx_2().h(px(1.)).bg(theme.line)),
            Item::Action {
                label,
                shortcut,
                destructive,
                checked,
                act,
            } => {
                let close = close.clone();
                list.child(
                    div()
                        .id(i)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_6()
                        .px_3()
                        .py(px(7.))
                        .rounded(px(12.))
                        .cursor_pointer()
                        .when(destructive, |el| el.text_color(theme.destructive))
                        .hover(move |s| s.bg(raised))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, window, cx| {
                            close(window, cx);
                            act(window, cx);
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .children(checked.map(|on| {
                                    div().w_4().flex_none().when(on, |el| {
                                        el.child(
                                            crate::widgets::icon("check")
                                                .size(px(12.))
                                                .text_color(theme.primary),
                                        )
                                    })
                                }))
                                .child(label),
                        )
                        .children(shortcut.map(|keys| {
                            div().text_size(px(12.)).text_color(theme.mist).child(keys)
                        })),
                )
            }
        };
    }
    deferred(
        anchored()
            .position(at)
            .snap_to_window_with_margin(px(8.))
            .child(list.with_animation("context-menu-in", motion::spring_quick(), |el, t| {
                el.opacity(t).mt(px(-4.0 * (1.0 - t)))
            })),
    )
    .with_priority(2)
    .into_any_element()
}

use std::rc::Rc;

use gpui::{
    AnimationExt, AnyElement, App, ElementId, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, deferred, div,
    prelude::FluentBuilder, px,
};

use crate::{
    motion,
    theme::Theme,
    widgets::{Disable, icon},
};

pub struct Select {
    pub id: ElementId,
    pub options: Vec<(SharedString, SharedString)>,
    pub value: SharedString,
    pub open: bool,
    pub width: f32,
    pub height: f32,
    pub disabled: bool,
}

type Toggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Pick = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

impl Select {
    pub fn new(
        id: impl Into<ElementId>,
        options: Vec<(SharedString, SharedString)>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            options,
            value: value.into(),
            open: false,
            width: 160.,
            height: 44.,
            disabled: false,
        }
    }

    pub fn render(
        self,
        theme: &Theme,
        toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
        pick: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let toggle: Toggle = Rc::new(toggle);
        let pick: Pick = Rc::new(pick);
        let label = self
            .options
            .iter()
            .find(|(v, _)| *v == self.value)
            .map(|(_, l)| l.clone())
            .unwrap_or_default();
        let raised = theme.raised;
        let open = self.open;
        let trigger = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .w(px(self.width))
            .h(px(self.height))
            .px_4()
            .rounded_full()
            .border_1()
            .border_color(if open { theme.primary } else { theme.primary.alpha(0.) })
            .bg(theme.field)
            .text_size(px(if self.height >= 40. { 16. } else { 14. }))
            .disabled(self.disabled)
            .when(!self.disabled, |el| {
                let toggle = toggle.clone();
                el.cursor_pointer()
                    .on_click(move |_, window, cx| toggle(!open, window, cx))
            })
            .child(div().truncate().child(label))
            .child(
                icon("chevron-down")
                    .size(px(12.))
                    .flex_none()
                    .text_color(theme.mist),
            );
        let mut root = div().relative().flex_none().child(trigger);
        if open && !self.disabled {
            let mut menu = div()
                .id("select-menu")
                .occlude()
                .mt_1()
                .p_1()
                .min_w(px(self.width))
                .max_h(px(320.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .rounded(px(20.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.panel)
                .shadow_lg()
                .text_color(theme.foreground)
                .on_mouse_down_out({
                    let toggle = toggle.clone();
                    move |_, window, cx| toggle(false, window, cx)
                });
            for (i, (value, label)) in self.options.iter().enumerate() {
                let current = *value == self.value;
                let value = value.clone();
                let pick = pick.clone();
                let toggle = toggle.clone();
                menu = menu.child(
                    div()
                        .id(i)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .px_3()
                        .py(px(10.))
                        .rounded(px(14.))
                        .text_size(px(14.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(raised))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, window, cx| {
                            toggle(false, window, cx);
                            pick(value.clone(), window, cx);
                        })
                        .child(
                            div()
                                .when(current, |el| el.font_weight(FontWeight::MEDIUM))
                                .child(label.clone()),
                        )
                        .when(current, |el| {
                            el.child(icon("check").size(px(12.)).text_color(theme.primary))
                        }),
                );
            }
            root = root.child(
                deferred(div().absolute().top(px(self.height)).left_0().child(
                    menu.with_animation("select-menu-in", motion::spring_quick(), |el, t| {
                        el.opacity(t).mt(px(4.0 - 4.0 * t))
                    }),
                ))
                .with_priority(1),
            );
        }
        root.into_any_element()
    }
}

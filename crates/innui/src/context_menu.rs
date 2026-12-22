//! The one context menu. Right-clicking collects items from every element under the pointer
//! that offers some, innermost first, and shows them together in sections. An element that
//! wants its items shown alone calls `cx.stop_propagation()` while giving them.

use gpui::{
    App, Context, Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, WeakEntity, Window, div,
};

use crate::{
    menu::{self, Item},
    theme::Theme,
};

struct Shown {
    at: Point<Pixels>,
    sections: Vec<Vec<Item>>,
}

#[derive(Default)]
pub struct ContextMenus {
    open: Option<Shown>,
    collecting: Option<Shown>,
    generation: usize,
}

struct Host(WeakEntity<ContextMenus>);

impl gpui::Global for Host {}

pub fn register(menus: &Entity<ContextMenus>, cx: &mut App) {
    cx.set_global(Host(menus.downgrade()));
}

/// Adds a section to the menu the current right-click opens.
pub fn contribute(at: Point<Pixels>, items: Vec<Item>, window: &mut Window, cx: &mut App) {
    let Some(host) = cx.try_global::<Host>().map(|h| h.0.clone()) else {
        return;
    };
    let _ = host.update(cx, |menus, cx| {
        if menus.collecting.is_none() {
            menus.collecting = Some(Shown { at, sections: Vec::new() });
            let host = cx.entity().downgrade();
            // Every element under the pointer has had its say once the event finishes.
            window.defer(cx, move |_, cx| {
                let _ = host.update(cx, |menus, cx| {
                    let shown = menus.collecting.take().filter(|s| !s.sections.is_empty());
                    if shown.is_some() {
                        menus.open = shown;
                        menus.generation += 1;
                        cx.notify();
                    }
                });
            });
        }
        if let (Some(collecting), false) = (menus.collecting.as_mut(), items.is_empty()) {
            collecting.sections.push(items);
        }
    });
}

/// Opens the menu with these items now, for menus opened some other way than right-clicking.
pub fn show(at: Point<Pixels>, items: Vec<Item>, cx: &mut App) {
    let Some(host) = cx.try_global::<Host>().map(|h| h.0.clone()) else {
        return;
    };
    let _ = host.update(cx, |menus, cx| {
        menus.open = Some(Shown { at, sections: vec![items] });
        menus.generation += 1;
        cx.notify();
    });
}

pub fn close(cx: &mut App) {
    let Some(host) = cx.try_global::<Host>().map(|h| h.0.clone()) else {
        return;
    };
    let _ = host.update(cx, |menus, cx| {
        if menus.open.take().is_some() {
            cx.notify();
        }
    });
}

impl Render for ContextMenus {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(open) = &self.open else {
            return div().into_any_element();
        };
        let theme = *cx.global::<Theme>();
        let mut items = Vec::new();
        for (i, section) in open.sections.iter().enumerate() {
            if i > 0 {
                items.push(Item::Separator);
            }
            items.extend(section.iter().cloned());
        }
        div()
            .id(("context-menu", self.generation))
            .child(menu::menu(open.at, items, &theme, |_, cx| close(cx)))
            .into_any_element()
    }
}

pub trait ContextMenuExt: InteractiveElement + Sized {
    /// Offers items for the context menu when this element is right-clicked. Return no items to
    /// offer nothing this time.
    fn context_menu(
        self,
        items: impl Fn(&MouseDownEvent, &mut Window, &mut App) -> Vec<Item> + 'static,
    ) -> Self {
        self.on_mouse_down(MouseButton::Right, move |event, window, cx| {
            let items = items(event, window, cx);
            contribute(event.position, items, window, cx);
        })
    }
}

impl<T: InteractiveElement> ContextMenuExt for T {}

/// Gives a view's items for [`ContextMenuExt::context_menu`], the way `cx.listener` gives its
/// event handlers.
pub fn items<V: 'static>(
    cx: &Context<V>,
    f: impl Fn(&mut V, &MouseDownEvent, &mut Window, &mut Context<V>) -> Vec<Item> + 'static,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) -> Vec<Item> + 'static {
    let view = cx.entity().downgrade();
    move |event, window, cx| view.update(cx, |view, cx| f(view, event, window, cx)).unwrap_or_default()
}

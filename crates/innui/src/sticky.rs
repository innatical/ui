use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    panic::Location,
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement,
    Pixels, ScrollEvent, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, div, point, prelude::FluentBuilder, px,
};

/// Pins its child `top` below the top of the scroll area it is in once the area has scrolled
/// it there. A child too tall to fit scrolls on its own, passing under whatever covers the
/// area's top `top`. Scrolling over it first scrolls the area `travel` (collapsing a large
/// title) and no further.
pub struct Sticky {
    id: ElementId,
    child: Option<AnyElement>,
    laid: Option<AnyElement>,
    natural: Rc<Cell<Pixels>>,
    top: Pixels,
    travel: Pixels,
}

pub fn sticky(id: impl Into<ElementId>, child: impl IntoElement, top: f32, travel: f32) -> Sticky {
    Sticky {
        id: id.into(),
        child: Some(child.into_any_element()),
        laid: None,
        natural: Rc::default(),
        top: px(top),
        travel: px(travel),
    }
}

#[derive(Default)]
struct Areas {
    stamp: u64,
    by_key: HashMap<SharedString, (u64, Bounds<Pixels>, ScrollHandle)>,
}

impl gpui::Global for Areas {}

/// Marks the bounds of a scroll area, so a [`Sticky`] inside it can scroll it.
pub fn scroll_area(key: SharedString, handle: ScrollHandle) -> impl IntoElement {
    canvas(
        move |bounds, _, cx| {
            let areas = cx.default_global::<Areas>();
            areas.stamp += 1;
            let stamp = areas.stamp;
            areas.by_key.insert(key, (stamp, bounds, handle));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

fn area_scroll(area: Bounds<Pixels>, cx: &App) -> Option<ScrollHandle> {
    let near = |a: Pixels, b: Pixels| (a - b).abs() < px(1.);
    cx.try_global::<Areas>()?
        .by_key
        .values()
        .filter(|(_, b, _)| {
            near(b.origin.x, area.origin.x)
                && near(b.origin.y, area.origin.y)
                && near(b.size.width, area.size.width)
                && near(b.size.height, area.size.height)
        })
        .max_by_key(|(stamp, ..)| *stamp)
        .map(|(_, _, handle)| handle.clone())
}

#[derive(Clone, Default)]
struct Scroll {
    handle: ScrollHandle,
    outer: Rc<RefCell<Option<ScrollHandle>>>,
    tall: Rc<Cell<bool>>,
    pinned: Rc<Cell<bool>>,
}

impl Scroll {
    fn wheel(&self, down: Pixels, travel: Pixels, window: &mut Window) -> bool {
        if !self.tall.get() {
            return false;
        }
        let inner = -self.handle.offset().y;
        let room = self.handle.max_offset().y.max(px(0.));
        let outer = self.outer.borrow().clone();
        let Some(outer) = outer else {
            if !self.pinned.get() {
                return false;
            }
            self.scroll_inner((inner + down).clamp(px(0.), room), window);
            return true;
        };
        let at = scrolled(&outer);
        if down > px(0.) {
            let take = down.min((travel - at).max(px(0.)));
            if take > px(0.) {
                scroll_to(&outer, at + take, window);
            }
            self.scroll_inner((inner + down - take).clamp(px(0.), room), window);
        } else if down < px(0.) {
            let up = -down;
            let take = up.min(inner);
            if take > px(0.) {
                self.scroll_inner(inner - take, window);
            }
            if up > take && at <= travel {
                scroll_to(&outer, at - (up - take), window);
            }
        }
        true
    }

    fn unwind(&self, up: Pixels, travel: Pixels, window: &mut Window) -> bool {
        let inner = -self.handle.offset().y;
        let outer = self.outer.borrow().clone();
        let Some(outer) = outer else { return false };
        if inner <= px(0.) || up <= px(0.) {
            return false;
        }
        let at = scrolled(&outer);
        let above = up.min((at - travel).max(px(0.)));
        let take = (up - above).min(inner);
        self.scroll_inner(inner - take, window);
        scroll_to(&outer, at - above - (up - above - take), window);
        true
    }

    fn scroll_inner(&self, to: Pixels, window: &mut Window) {
        self.handle.set_offset(point(self.handle.offset().x, -to));
        window.refresh();
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Pin {
    room: Pixels,
    natural: Pixels,
    pinned: bool,
}

fn scrolled(outer: &ScrollHandle) -> Pixels {
    (-outer.offset().y).max(px(0.))
}

fn scroll_to(outer: &ScrollHandle, to: Pixels, window: &mut Window) {
    let to = to.clamp(px(0.), outer.max_offset().y.max(px(0.)));
    outer.set_offset(point(outer.offset().x, -to));
    window.refresh();
}

pub struct Prepainted {
    area: Hitbox,
    own: Bounds<Pixels>,
    scroll: Scroll,
}

impl Element for Sticky {
    type RequestLayoutState = ();
    type PrepaintState = Option<Prepainted>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let pin = id
            .map(|id| {
                window.with_element_state(id, |pin: Option<Pin>, _| {
                    (pin.unwrap_or_default(), pin.unwrap_or_default())
                })
            })
            .unwrap_or_default();
        let scroll = id
            .map(|id| {
                window.with_element_state(id, |scroll: Option<Scroll>, _| {
                    let scroll = scroll.unwrap_or_default();
                    (scroll.clone(), scroll)
                })
            })
            .unwrap_or_default();
        scroll.tall.set(pin.natural + self.top > pin.room + px(0.5));
        scroll.pinned.set(pin.pinned);
        let travel = self.travel;
        let child = self
            .child
            .take()
            .unwrap_or_else(|| div().into_any_element());
        let natural = self.natural.clone();
        let probe = canvas(
            move |bounds, _, _| natural.set(bounds.size.height),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let scroller = div()
            .id("sticky-scroll")
            .pt(self.top)
            .when(pin.room > px(0.), |el| el.max_h(pin.room))
            .track_scroll(&scroll.handle)
            .overflow_hidden()
            .child(div().relative().flex_none().child(child).child(probe));
        let mut laid = div()
            .id("sticky")
            .flex_none()
            .self_start()
            .mt(-self.top)
            .on_scroll(move |event, window, cx| {
                let down = -event.delta.pixel_delta(window.line_height()).y;
                if scroll.wheel(down, travel, window) {
                    cx.stop_propagation();
                }
            })
            .child(scroller)
            .into_any_element();
        let layout = laid.request_layout(window, cx);
        self.laid = Some(laid);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Prepainted> {
        let area = window.content_mask().bounds;
        let top = area.origin.y;
        let shift = (top - bounds.origin.y).max(px(0.));
        if let Some(laid) = &mut self.laid {
            window.with_element_offset(point(px(0.), shift), |window| laid.prepaint(window, cx));
        }
        let outer = area_scroll(area, cx);
        let pin = Pin {
            room: area.size.height.max(self.top + px(120.)),
            natural: self.natural.get(),
            pinned: bounds.origin.y <= top + px(0.5),
        };
        let id = id?;
        let scroll = window.with_element_state(id, |scroll: Option<Scroll>, _| {
            let scroll = scroll.unwrap_or_default();
            *scroll.outer.borrow_mut() = outer;
            scroll.pinned.set(pin.pinned);
            scroll.tall.set(pin.natural + self.top > pin.room + px(0.5));
            (scroll.clone(), scroll)
        });
        let old = window.with_element_state(id, |old: Option<Pin>, _| (old, pin));
        let moved = old.is_none_or(|old| {
            (old.room - pin.room).abs() > px(0.5) || (old.natural - pin.natural).abs() > px(0.5)
        });
        if moved {
            window.refresh();
        }
        Some(Prepainted {
            area: window.insert_hitbox(area, HitboxBehavior::Normal),
            own: Bounds { origin: point(bounds.origin.x, bounds.origin.y + shift), size: bounds.size },
            scroll,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        prepainted: &mut Option<Prepainted>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(Prepainted { area, own, scroll }) = prepainted.take() {
            let travel = self.travel;
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || own.contains(&event.position)
                    || !area.should_handle_scroll(window)
                {
                    return;
                }
                let up = event.delta.pixel_delta(window.line_height()).y;
                if scroll.unwind(up, travel, window) {
                    cx.stop_propagation();
                }
            });
        }
        if let Some(laid) = &mut self.laid {
            laid.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, ScrollDelta, TestAppContext, VisualTestContext, size};

    use super::*;

    struct Page {
        scroll: ScrollHandle,
        sidebar: f32,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sidebar = div().debug_selector(|| "sidebar".into()).w(px(100.)).h(px(self.sidebar));
            div()
                .relative()
                .size_full()
                .child(scroll_area("page".into(), self.scroll.clone()))
                .child(
                    div()
                        .id("content")
                        .absolute()
                        .inset_0()
                        .track_scroll(&self.scroll)
                        .overflow_y_scroll()
                        .child(
                            div()
                                .flex()
                                .child(sticky("sidebar", sidebar, 0., 0.))
                                .child(div().flex_1().h(px(3000.))),
                        ),
                )
        }
    }

    fn open(cx: &mut TestAppContext, sidebar: f32) -> (ScrollHandle, &mut VisualTestContext) {
        let scroll = ScrollHandle::new();
        let handle = scroll.clone();
        let (_, cx) = cx.add_window_view(|_, _| Page { scroll: handle, sidebar });
        cx.simulate_resize(size(px(400.), px(400.)));
        cx.run_until_parked();
        (scroll, cx)
    }

    fn wheel(cx: &mut VisualTestContext, x: f32, y: f32) {
        cx.simulate_event(ScrollEvent {
            position: point(px(x), px(100.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(y))),
            ..Default::default()
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn a_tall_sidebar_never_scrolls_the_page(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, 1000.);
        for _ in 0..3 {
            wheel(cx, 50., -500.);
        }
        assert_eq!(page.offset().y, px(0.));
        assert_eq!(cx.debug_bounds("sidebar").unwrap().origin.y, px(-600.));

        wheel(cx, 300., -200.);
        assert_eq!(page.offset().y, px(-200.));
        for _ in 0..3 {
            wheel(cx, 50., 500.);
        }
        assert_eq!(page.offset().y, px(-200.));
        assert_eq!(cx.debug_bounds("sidebar").unwrap().origin.y, px(0.));
    }

    #[gpui::test]
    fn a_sidebar_that_fits_scrolls_the_page(cx: &mut TestAppContext) {
        let (page, cx) = open(cx, 200.);
        wheel(cx, 50., -200.);
        assert_eq!(page.offset().y, px(-200.));
    }
}

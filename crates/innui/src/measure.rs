use std::{cell::Cell, rc::Rc};

use gpui::{EntityId, IntoElement, Styled, canvas};

#[derive(Clone, Default)]
pub struct Width(Rc<Cell<f32>>);

impl Width {
    pub fn get(&self) -> f32 {
        self.0.get()
    }

    pub fn probe(&self, owner: EntityId) -> impl IntoElement {
        let cell = self.0.clone();
        canvas(
            move |bounds, _, cx| {
                let width = f32::from(bounds.size.width);
                if (width - cell.get()).abs() > 1.0 {
                    cell.set(width);
                    cx.defer(move |cx| cx.notify(owner));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    }
}

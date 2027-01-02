use gpui::{Window, WindowAppearance, div, prelude::*, px, rgb};

#[derive(Default)]
pub struct Counter {
    count: usize,
    pub(crate) dark_override: Option<bool>,
}

impl Render for Counter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.dark_override.unwrap_or(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        let (background, button, text) = if dark {
            (0x171717, 0xe5e5e5, 0x171717)
        } else {
            (0xf5f5f5, 0x171717, 0xffffff)
        };

        div()
            .size_full()
            .bg(rgb(background))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("counter")
                    .cursor_pointer()
                    .rounded(px(6.))
                    .px_5()
                    .py_3()
                    .bg(rgb(button))
                    .text_color(rgb(text))
                    .child(format!("Count: {}", self.count))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}

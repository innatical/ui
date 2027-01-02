#![no_main]

mod counter;

use std::borrow::Cow;

use counter::Counter;
use gpui::{AppContext, WindowOptions};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx| {
        // GPUI's canvas cannot use CSS or system fonts directly.
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../fonts/IBMPlexSans-Regular.ttf"
            ))])
            .expect("load the demo's IBM Plex Sans font");

        let window = cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| {
                cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                    .detach();
                Counter::default()
            })
        });

        cx.spawn(async move |cx| {
            let result = window.await;
            if let Some(document) = web_sys::window().and_then(|window| window.document()) {
                let status = document.get_element_by_id("status");
                match result {
                    Ok(window) => {
                        if let Some(root) = document.document_element() {
                            let mut app = cx.clone();
                            let mut sync_theme = move || {
                                let theme = web_sys::window()
                                    .and_then(|window| window.document())
                                    .and_then(|document| document.document_element())
                                    .and_then(|root| root.get_attribute("data-theme"));
                                let dark_override = match theme.as_deref() {
                                    Some("dark") => Some(true),
                                    Some("light") => Some(false),
                                    _ => None,
                                };
                                let _ = window.update(&mut app, |counter, _, cx| {
                                    counter.dark_override = dark_override;
                                    cx.notify();
                                });
                            };
                            sync_theme();
                            let callback = Closure::<dyn FnMut()>::new(sync_theme).into_js_value();
                            root.add_event_listener_with_callback(
                                "gpui-theme-change",
                                callback.unchecked_ref(),
                            )
                            .expect("listen for site theme changes");
                        }
                        if let Some(status) = status {
                            status.remove();
                        }
                    }
                    Err(error) => {
                        if let Some(status) = status {
                            status.set_text_content(Some(&format!(
                                "Could not open the GPUI demo window: {error}"
                            )));
                        }
                    }
                }
            }
        })
        .detach();
    });
}

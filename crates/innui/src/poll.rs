use std::time::Duration;

use futures::channel::oneshot;
use gpui::{App, AsyncApp};

#[derive(Default)]
struct Hidden {
    hidden: bool,
    waiters: Vec<oneshot::Sender<()>>,
}

impl gpui::Global for Hidden {}

pub fn set_visible(visible: bool, cx: &mut App) {
    let state = cx.default_global::<Hidden>();
    state.hidden = !visible;
    if visible {
        for waiter in state.waiters.drain(..) {
            let _ = waiter.send(());
        }
    }
}

pub async fn wait(every: Duration, cx: &mut AsyncApp) {
    cx.background_executor().timer(every).await;
    let resumed = cx.update(|cx| {
        let state = cx.default_global::<Hidden>();
        state.hidden.then(|| {
            let (send, receive) = oneshot::channel();
            state.waiters.push(send);
            receive
        })
    });
    if let Some(resumed) = resumed {
        let _ = resumed.await;
    }
}

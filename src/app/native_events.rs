use std::{sync::mpsc::TryRecvError, time::Duration};

use gpui::{Context, Window};

use crate::{
    app::state::{Page, PeeHole},
    platform::events::{self, NativeEvent},
};

impl PeeHole {
    pub fn init_native_events(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.native_event_task.is_some() {
            return;
        }

        let receiver = events::init();

        let task = cx.spawn_in(window, async move |this, cx| {
            loop {
                loop {
                    match receiver.try_recv() {
                        Ok(event) => {
                            let result = this.update_in(cx, |this, window, cx| {
                                this.handle_native_event(event, window, cx);
                            });

                            if result.is_err() {
                                return;
                            }
                        }

                        Err(TryRecvError::Empty) => {
                            break;
                        }

                        Err(TryRecvError::Disconnected) => {
                            return;
                        }
                    }
                }

                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
            }
        });

        self.native_event_task = Some(task);
    }

    fn handle_native_event(
        &mut self,
        event: NativeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            NativeEvent::HotkeyOpened => {
                self.current_page = Page::Home;
                self.context_menu = None;
                self.cancel_pending_drag();

                if !self.editor.is_active() {
                    self.focus_search(window, cx);
                }
            }

            NativeEvent::HotkeyHidden => {
                self.context_menu = None;
                self.cancel_pending_drag();
            }

            NativeEvent::Drop(content) => {
                self.handle_drop(content, cx);
            }
        }

        cx.notify();
    }
}

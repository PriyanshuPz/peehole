use std::{sync::mpsc::TryRecvError, time::Duration};

use gpui::{Context, Window};

use crate::{
    app::state::{Page, PeeHole},
    error::AppResult,
    platform::events::{self, NativeEvent},
};

const EVENT_POLL_INTERVAL: Duration = Duration::from_millis(16);
const MAX_EVENTS_PER_POLL: usize = 64;

impl PeeHole {
    pub fn init_native_events(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AppResult<()> {
        if self.native_event_task.is_some() {
            return Ok(());
        }

        let receiver = events::init()?;

        let task = cx.spawn_in(window, async move |this, cx| {
            tracing::debug!("Native event listener started");

            loop {
                for _ in 0..MAX_EVENTS_PER_POLL {
                    match receiver.try_recv() {
                        Ok(event) => {
                            let result = this.update_in(cx, |this, window, cx| {
                                this.handle_native_event(event, window, cx);
                            });

                            if result.is_err() {
                                tracing::debug!(
                                    "Native event listener stopped: \
                                     application context unavailable"
                                );

                                return;
                            }
                        }

                        Err(TryRecvError::Empty) => {
                            break;
                        }

                        Err(TryRecvError::Disconnected) => {
                            tracing::debug!("Native event channel disconnected");

                            return;
                        }
                    }
                }

                cx.background_executor().timer(EVENT_POLL_INTERVAL).await;
            }
        });

        self.native_event_task = Some(task);

        Ok(())
    }

    pub fn shutdown_native_events(&mut self) {
        self.native_event_task.take();

        events::shutdown();

        tracing::debug!("Native event listener shut down");
    }

    fn handle_native_event(
        &mut self,
        event: NativeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            NativeEvent::ChristmasHatClicked => {
                let enabled = self.christmas.toggle_snowfall();

                tracing::debug!(enabled, "Christmas snowfall toggled");
            }
            NativeEvent::HotkeyOpened => {
                tracing::debug!("Window opened through global hotkey");

                self.current_page = Page::Home;
                self.context_menu = None;
                self.cancel_pending_drag();

                if !self.editor.is_active() {
                    self.focus_search(window, cx);
                }
            }

            NativeEvent::HotkeyHidden => {
                tracing::debug!("Window hidden through global hotkey");

                self.context_menu = None;
                self.cancel_pending_drag();
            }

            NativeEvent::Drop(content) => {
                self.handle_drop(content, cx);
            }

            NativeEvent::Error {
                operation,
                title,
                error,
            } => {
                self.handle_error_with_title(operation, title, &error, cx);
            }
        }

        cx.notify();
    }
}

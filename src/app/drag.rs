use std::{path::PathBuf, sync::mpsc, time::Duration};

use gpui::{Context, Pixels, Point, Window};
use uuid::Uuid;

use crate::{
    app::state::PeeHole, models::item::ItemContent, platform::drag_n_drop::DropContent,
    state::drag::DragState,
};

impl PeeHole {
    pub fn init_drop_target(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.drag.is_registered() {
            return;
        }

        let (sender, receiver) = mpsc::channel::<DropContent>();

        let registered = self.drag.register(window, move |content| {
            if let Err(err) = sender.send(content) {
                eprintln!("Failed to deliver drop: {err}");
            }
        });

        if !registered {
            return;
        }

        let task = cx.spawn(async move |this, cx| {
            loop {
                loop {
                    match receiver.try_recv() {
                        Ok(content) => {
                            let result = this.update(cx, |this, cx| {
                                this.handle_drop(content, cx);
                            });

                            if result.is_err() {
                                return;
                            }
                        }

                        Err(mpsc::TryRecvError::Empty) => {
                            break;
                        }

                        Err(mpsc::TryRecvError::Disconnected) => {
                            return;
                        }
                    }
                }

                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
            }
        });

        self.drag.set_task(task);
    }

    fn get_drag_paths(&self, id: Uuid) -> Vec<PathBuf> {
        let is_selected = self.selection.contains(&id);

        self.workspace
            .active_session
            .items
            .iter()
            .filter(|item| {
                if is_selected {
                    self.selection.contains(&item.id)
                } else {
                    item.id == id
                }
            })
            .filter_map(|item| item.path())
            .filter(|path| path.exists())
            .cloned()
            .collect()
    }

    fn start_native_drag(&self, id: Uuid, cx: &mut Context<Self>) {
        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        match &item.content {
            ItemContent::File { .. } => {
                let paths = self.get_drag_paths(id);

                if paths.is_empty() {
                    return;
                }

                cx.defer(move |_| {
                    DragState::drag_files(&paths);
                });
            }

            ItemContent::Text { text } => {
                let text = text.clone();

                cx.defer(move |_| {
                    DragState::drag_text(&text);
                });
            }
        }
    }

    pub fn begin_pending_drag(&mut self, id: Uuid, position: Point<Pixels>) {
        self.drag.cancel();

        if self.editor.is_active() {
            return;
        }
        self.drag.begin(id, position);
    }

    pub fn cancel_pending_drag(&mut self) {
        self.drag.cancel();
    }

    pub fn update_pending_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(id) = self.drag.take_ready(position) else {
            return;
        };

        if self.editor.is_active() {
            return;
        }

        if !self.selection.contains(&id) {
            self.select_item(id, false, false);
        }

        self.start_native_drag(id, cx);

        cx.notify();
    }

    pub fn handle_drop(&mut self, content: DropContent, cx: &mut Context<Self>) {
        match content {
            DropContent::Text(text) => {
                self.add_text(text);
            }

            DropContent::Files(paths) => {
                self.add_files(paths);
            }
        }

        cx.notify();
    }
}

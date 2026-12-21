use std::path::PathBuf;

use gpui::{Context, Pixels, Point, Window};
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    models::item::ItemContent,
    platform::{
        drag_n_drop::{DragMode, DragRequest, DropContent, request_drag},
        window::get_hwnd,
    },
};

impl PeeHole {
    pub fn init_drop_target(&mut self, window: &Window) {
        if self.drag.is_registered() {
            return;
        }

        self.drag.register(window, |content| {
            crate::platform::events::emit(crate::platform::events::NativeEvent::Drop(content));
        });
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

    pub(crate) fn start_native_drag(&self, id: Uuid, mode: DragMode, window: &Window) {
        let Some(hwnd) = get_hwnd(window) else {
            return;
        };

        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        let request = match &item.content {
            ItemContent::File { .. } => {
                let paths = self.get_drag_paths(id);

                if paths.is_empty() {
                    return;
                }

                DragRequest::Files(paths, mode)
            }

            ItemContent::Text { text } => DragRequest::Text(text.clone(), mode),
        };

        request_drag(hwnd, request);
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

    pub fn update_pending_drag(
        &mut self,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.drag.take_ready(position) else {
            return;
        };

        if self.editor.is_active() {
            return;
        }

        if !self.selection.contains(&id) {
            self.select_item(id, false, false);
        }

        self.start_native_drag(id, DragMode::Mouse, window);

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

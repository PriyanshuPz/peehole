use std::path::PathBuf;

use gpui::{Context, Pixels, Point, Window};
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    error::{AppError, AppResult},
    models::item::ItemContent,
    platform::{
        drag_n_drop::{DragMode, DragRequest, DropContent, request_drag},
        events::{self, NativeEvent},
        window::get_hwnd,
    },
};

impl PeeHole {
    pub fn init_drop_target(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.drag.is_registered() {
            return;
        }

        let result = self.drag.register(window, |content| {
            events::emit(NativeEvent::Drop(content));
        });

        match result {
            Ok(()) => {
                tracing::info!("Native drop target registered");
            }

            Err(error) => {
                self.handle_error_with_title(
                    "drag.drop_target.register",
                    "Failed to enable drag and drop",
                    &error,
                    cx,
                );
            }
        }
    }

    fn get_drag_paths(&self, id: Uuid) -> AppResult<Vec<PathBuf>> {
        let is_selected = self.selection.contains(&id);

        let mut paths = Vec::new();

        for item in &self.workspace.active_session.items {
            let included = if is_selected {
                self.selection.contains(&item.id)
            } else {
                item.id == id
            };

            if !included {
                continue;
            }

            let Some(path) = item.path() else {
                continue;
            };

            match path.try_exists() {
                Ok(true) => {
                    paths.push(path.clone());
                }

                Ok(false) => {
                    tracing::warn!(
                        item_id = %item.id,
                        "Drag source no longer exists"
                    );
                }

                Err(error) => {
                    tracing::warn!(
                        item_id = %item.id,
                        kind = ?error.kind(),
                        os_error = ?error.raw_os_error(),
                        "Failed to access drag source"
                    );
                }
            }
        }

        if paths.is_empty() {
            return Err(AppError::NoDraggableFiles);
        }

        Ok(paths)
    }

    fn request_native_drag(&self, id: Uuid, mode: DragMode, window: &Window) -> AppResult<()> {
        let hwnd = get_hwnd(window)?;

        let item = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
            .ok_or(AppError::NotFound)?;

        let request = match &item.content {
            ItemContent::File { .. } => {
                let paths = self.get_drag_paths(id)?;

                tracing::debug!(file_count = paths.len(), "Preparing native file drag");

                DragRequest::Files(paths, mode)
            }

            ItemContent::Text { text } => {
                tracing::debug!(text_length = text.len(), "Preparing native text drag");

                DragRequest::Text(text.clone(), mode)
            }
        };

        request_drag(hwnd, request)?;

        tracing::debug!("Native drag request submitted");

        Ok(())
    }

    pub(crate) fn start_native_drag(
        &mut self,
        id: Uuid,
        mode: DragMode,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = self.request_native_drag(id, mode, window) {
            self.handle_error_with_title("drag.request", "Failed to start drag", &error, cx);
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

        self.start_native_drag(id, DragMode::Mouse, window, cx);

        cx.notify();
    }

    pub fn handle_drop(&mut self, content: DropContent, cx: &mut Context<Self>) {
        match content {
            DropContent::Files(paths) => {
                self.add_files(paths, cx);
            }

            DropContent::Text(text) => {
                self.add_text(text, cx);
            }
        }
    }
}

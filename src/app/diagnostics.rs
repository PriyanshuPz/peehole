use gpui::{ClipboardItem, Context};

use crate::{
    app::state::PeeHole,
    diagnostics::{DiagnosticInfo, crashes_directory, logs_directory},
};

impl PeeHole {
    pub fn open_logs_folder(&mut self, cx: &mut Context<Self>) {
        let result = logs_directory().and_then(open::that_detached);

        match result {
            Ok(()) => {
                tracing::debug!("Opened logs directory");
            }

            Err(error) => {
                self.handle_error_with_title(
                    "diagnostics.logs.open",
                    "Failed to open logs folder",
                    &error.into(),
                    cx,
                );
            }
        }
    }

    pub fn open_crashes_folder(&mut self, cx: &mut Context<Self>) {
        let result = crashes_directory().and_then(open::that_detached);

        match result {
            Ok(()) => {
                tracing::debug!("Opened crash reports directory");
            }

            Err(error) => {
                self.handle_error_with_title(
                    "diagnostics.crashes.open",
                    "Failed to open crash reports",
                    &error.into(),
                    cx,
                );
            }
        }
    }

    pub fn copy_diagnostic_info(&mut self, cx: &mut Context<Self>) {
        let info = DiagnosticInfo::collect();

        cx.write_to_clipboard(ClipboardItem::new_string(info.summary()));

        self.toast_success("Diagnostic information copied", cx);
    }
}

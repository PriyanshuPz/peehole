use gpui::Context;
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    error::{AppError, report_error},
    models::toast::Toast,
};

impl PeeHole {
    pub fn show_toast(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let id = toast.id;
        let persistent = toast.persistent;
        let duration = toast.kind.duration();

        if !self.toasts.push(toast) {
            return;
        }

        if !persistent {
            let executor = cx.background_executor().clone();

            let task = cx.spawn(async move |this, cx| {
                executor.timer(duration).await;

                let _ = this.update(cx, |this, cx| {
                    this.toasts.dismiss(id);

                    cx.notify();
                });
            });

            self.toasts.set_task(id, task);
        }

        cx.notify();
    }

    pub fn dismiss_toast(&mut self, id: Uuid, cx: &mut Context<Self>) {
        self.toasts.dismiss(id);

        cx.notify();
    }

    pub fn clear_toasts(&mut self, cx: &mut Context<Self>) {
        self.toasts.clear();

        cx.notify();
    }

    pub fn toast_success(&mut self, title: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast(Toast::success(title), cx);
    }

    pub fn toast_error(&mut self, title: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast(Toast::error(title), cx);
    }

    pub fn toast_warning(&mut self, title: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast(Toast::warning(title), cx);
    }

    pub fn toast_info(&mut self, title: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast(Toast::info(title), cx);
    }

    pub fn handle_error(
        &mut self,
        operation: &'static str,
        error: &AppError,
        cx: &mut Context<Self>,
    ) {
        report_error(operation, error);

        if error.is_cancelled() {
            return;
        }

        self.show_toast(Toast::error(error.user_message()), cx);
    }

    pub fn handle_error_with_title(
        &mut self,
        operation: &'static str,
        title: impl Into<String>,
        error: &AppError,
        cx: &mut Context<Self>,
    ) {
        report_error(operation, error);

        if error.is_cancelled() {
            return;
        }

        self.show_toast(Toast::error(title).description(error.user_message()), cx);
    }

    pub fn handle_persistent_error(
        &mut self,
        operation: &'static str,
        title: impl Into<String>,
        error: &AppError,
        cx: &mut Context<Self>,
    ) {
        report_error(operation, error);

        if error.is_cancelled() {
            return;
        }

        self.show_toast(
            Toast::error(title)
                .description(error.user_message())
                .persistent(),
            cx,
        );
    }
}

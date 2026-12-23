use gpui::{
    App, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    WeakEntity, Window, div,
};

use crate::{
    app::state::PeeHole,
    components::quick_look::{quick_look_content, quick_look_unavailable},
    error::{AppError, AppResult, report_error},
    models::{
        appearance::AppTheme,
        item::{Item, ItemContent},
    },
    theme::PeeholeTheme,
};

pub struct QuickLook {
    pub item: Item,
    pub focus: FocusHandle,
    pub owner: WeakEntity<PeeHole>,

    preview_available: bool,
}

impl QuickLook {
    pub fn new(item: Item, owner: WeakEntity<PeeHole>, cx: &App) -> Self {
        Self {
            item,
            owner,
            focus: cx.focus_handle(),
            preview_available: true,
        }
    }

    fn try_navigate(
        &mut self,
        direction: isize,
        cx: &mut Context<Self>,
    ) -> AppResult<Option<Item>> {
        let current = self.item.id;

        self.owner
            .update(cx, |owner, cx| {
                let ids = owner.visible_item_ids();

                let index = ids
                    .iter()
                    .position(|id| *id == current)
                    .ok_or(AppError::NotFound)?;

                let Some(next) = index.checked_add_signed(direction) else {
                    return Ok(None);
                };

                let Some(&id) = ids.get(next) else {
                    return Ok(None);
                };

                let item = owner
                    .workspace
                    .active_session
                    .items
                    .iter()
                    .find(|item| item.id == id)
                    .ok_or(AppError::NotFound)?
                    .clone();

                owner.selection.select(id, &ids, false, false);

                cx.notify();

                Ok(Some(item))
            })
            .map_err(|error| {
                tracing::debug!(
                    error = %error,
                    "Failed to access Quick Look owner"
                );

                AppError::QuickLookOwnerUnavailable
            })?
    }

    fn navigate(&mut self, direction: isize, cx: &mut Context<Self>) {
        match self.try_navigate(direction, cx) {
            Ok(Some(item)) => {
                tracing::trace!(
                    previous_item_id = %self.item.id,
                    item_id = %item.id,
                    direction,
                    "Quick Look item changed"
                );

                self.item = item;
                self.refresh_preview(cx);
            }

            Ok(None) => {
                // Reaching a navigation boundary is normal.
            }

            Err(error) => {
                if matches!(&error, AppError::QuickLookOwnerUnavailable) {
                    report_error("quick_look.navigate", &error);

                    return;
                }

                let result = self.owner.update(cx, |owner, cx| {
                    owner.handle_error_with_title(
                        "quick_look.navigate",
                        "Failed to navigate preview",
                        &error,
                        cx,
                    );
                });

                if result.is_err() {
                    report_error("quick_look.navigate", &error);
                }
            }
        }
    }

    fn validate_preview(&self) -> AppResult<()> {
        if let ItemContent::File { path } = &self.item.content {
            if !path.try_exists()? {
                return Err(AppError::FileMissing);
            }
        }

        Ok(())
    }

    pub fn refresh_preview(&mut self, cx: &mut Context<Self>) {
        match self.validate_preview() {
            Ok(()) => {
                self.preview_available = true;
            }

            Err(error) => {
                self.preview_available = false;

                let result = self.owner.update(cx, |owner, cx| {
                    owner.handle_error_with_title(
                        "quick_look.preview",
                        "Failed to load preview",
                        &error,
                        cx,
                    );
                });

                if result.is_err() {
                    report_error("quick_look.preview", &error);
                }
            }
        }

        cx.notify();
    }
}

impl Render for QuickLook {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = PeeholeTheme::global(cx);
        let colors = theme.colors;
        let is_dark = theme.resolved_theme != AppTheme::Light;

        div()
            .id("quick-look-root")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.background)
            .text_color(colors.foreground)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "space" | "escape" => {
                        if !event.is_held {
                            tracing::trace!("Quick Look dismissed");

                            window.remove_window();
                        }
                    }

                    "left" => {
                        this.navigate(-1, cx);
                    }

                    "right" => {
                        this.navigate(1, cx);
                    }

                    _ => return,
                }

                cx.stop_propagation();
            }))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .p_3()
                    .child(if self.preview_available {
                        quick_look_content(&self.item, colors, is_dark)
                    } else {
                        quick_look_unavailable(colors)
                    }),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_t_1()
                    .border_color(colors.border)
                    .py_2()
                    .text_xs()
                    .text_color(colors.foreground_muted)
                    .child("← → to navigate · Space / Esc to close"),
            )
    }
}

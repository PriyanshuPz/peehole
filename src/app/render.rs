use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, Styled, Window,
    deferred, div, prelude::FluentBuilder,
};

use crate::{
    app::state::{Page, PeeHole},
    components::{
        context_menu::context_menu, drag_bar::drag_bar, text_edit_modal::text_edit_modal,
        toast::toast_container,
    },
    easter_eggs::christmas::snow::snowfall,
    models::appearance::AppTheme,
    theme::PeeholeTheme,
    views::{
        about::about_page, diagnostics::diagnostics_page, home::home_page, settings::settings_page,
    },
};

impl Render for PeeHole {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = PeeholeTheme::global(cx);
        let colors = theme.colors;

        let background_opacity = match theme.resolved_theme {
            AppTheme::Light => 0.97,
            AppTheme::Dark => 0.90,
            AppTheme::Midnight => 0.94,
            AppTheme::Oled => 1.0,
            AppTheme::System => 0.94,
        };

        let light_theme = theme.resolved_theme == AppTheme::Light;

        let snowing = self.christmas.is_snowing() && !theme.duration(200).is_zero();

        let snow_elapsed = self.christmas.elapsed();

        if snowing {
            window.request_animation_frame();
        }

        if self.current_page == Page::Home {
            self.load_pending_previews(cx);
        }

        let menu_state = self.context_menu.clone();

        div()
            .id("peehole-root")
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .overflow_hidden()
            .bg(colors.background.opacity(background_opacity))
            .text_color(colors.foreground)
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if this.current_page != Page::Home {
                    return;
                }

                if this.handle_workspace_keyboard(event, window, cx)
                    || this.handle_quick_look_key(event, window, cx)
                {
                    cx.stop_propagation();
                }
            }))
            .on_mouse_move(
                cx.listener(|this, event: &gpui::MouseMoveEvent, window, cx| {
                    if this.context_menu.is_some() || this.editor.text().is_some() {
                        this.cancel_pending_drag();
                        return;
                    }

                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_pending_drag(event.position, window, cx);
                    } else {
                        this.cancel_pending_drag();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.cancel_pending_drag();
                }),
            )
            .child(drag_bar(
                self.settings.is_pinned_top,
                self.current_page,
                self.updates.status.available().is_some(),
                cx,
            ))
            .child(
                div()
                    .id("page-container")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .overflow_hidden()
                    .child(match self.current_page {
                        Page::Home => home_page(
                            &self.workspace,
                            &self.selection,
                            &self.editor,
                            &self.search,
                            window,
                            cx,
                        )
                        .into_any_element(),

                        Page::Settings => {
                            settings_page(&self.settings, &self.updates, cx).into_any_element()
                        }

                        Page::About => about_page(&self.updates, cx).into_any_element(),

                        Page::Diagnostics => diagnostics_page(cx).into_any_element(),
                    }),
            )
            // Christmas snowfall overlay
            .when(snowing, |root| {
                root.child(deferred(snowfall(snow_elapsed, light_theme)).with_priority(10))
            })
            // Context menu
            .when_some(menu_state, |root, menu| {
                root.child(deferred(context_menu(&menu, window, cx)).with_priority(90))
            })
            // Text editor
            .when_some(self.editor.text(), |root, editor| {
                root.child(deferred(text_edit_modal(&editor.input, cx)).with_priority(100))
            })
            // Toast notifications
            .when(!self.toasts.is_empty(), |root| {
                root.child(deferred(toast_container(self.toasts.items(), cx)).with_priority(100))
            })
            .into_any_element()
    }
}

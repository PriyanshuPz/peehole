use crate::{
    app::state::{Page, PeeHole},
    platform::window::{hide_window, start_window_drag},
    theme::{PeeholeTheme, colors::ThemeColors},
};

use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, svg,
};

pub fn drag_bar(
    is_pinned: bool,
    current_page: Page,
    has_update: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;
    let settings_active = matches!(
        current_page,
        Page::Settings | Page::About | Page::Diagnostics
    );

    div()
        .id("drag-bar")
        .w_full()
        .h(px(32.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(colors.background.opacity(0.95))
        .px_2()
        .gap_1()
        .child(
            div()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        if let Err(error) = start_window_drag(window) {
                            this.handle_error_with_title(
                                "window.drag",
                                "Failed to move window",
                                &error,
                                cx,
                            );
                        }
                    }),
                )
                .child(
                    div()
                        .w(px(36.0))
                        .h(px(4.0))
                        .rounded_full()
                        .bg(colors.foreground_subtle.opacity(0.6)),
                ),
        )
        .child(
            window_button(
                "settings-button",
                "icons/settings.svg",
                settings_active,
                false,
                colors,
            )
            .relative()
            .when(has_update, |button| {
                button.child(
                    div()
                        .absolute()
                        .top(px(1.0))
                        .right(px(1.0))
                        .size(px(8.0))
                        .rounded_full()
                        .border_1()
                        .border_color(colors.background)
                        .bg(colors.accent),
                )
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.current_page = match this.current_page {
                    Page::Home => Page::Settings,
                    Page::Settings => Page::Home,
                    Page::About => Page::Settings,
                    Page::Diagnostics => Page::Settings,
                };

                cx.notify();
            })),
        )
        .child(
            window_button(
                "pin-button",
                if is_pinned {
                    "icons/pin-off.svg"
                } else {
                    "icons/pin.svg"
                },
                is_pinned,
                false,
                colors,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.toggle_pin(window, cx);

                cx.notify();
            })),
        )
        // Close
        .child(
            window_button("min-button", "icons/x.svg", false, true, colors).on_click(cx.listener(
                |this, _, window, cx| {
                    if this.settings.settings.close_to_quit || !this.settings.tray_available {
                        cx.quit();
                        return;
                    }

                    if let Err(error) = hide_window(window) {
                        this.handle_error_with_title(
                            "window.hide",
                            "Failed to hide window",
                            &error,
                            cx,
                        );
                    }
                },
            )),
        )
}

fn window_button(
    id: &'static str,
    icon: &'static str,
    active: bool,
    destructive: bool,
    colors: ThemeColors,
) -> Stateful<Div> {
    let foreground = if active {
        colors.accent
    } else {
        colors.foreground_muted
    };

    let hover_background = if destructive {
        colors.danger.opacity(0.15)
    } else if active {
        colors.accent.opacity(0.2)
    } else {
        colors.surface_hover
    };

    let hover_foreground = if destructive {
        colors.danger
    } else {
        foreground
    };

    div()
        .id(id)
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .text_color(foreground)
        .when(active, |button| button.bg(colors.selection))
        .hover(move |style| style.bg(hover_background).text_color(hover_foreground))
        .child(svg().path(icon).size(px(16.0)).text_color(foreground))
}

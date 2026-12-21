use crate::{
    animation::ease_out,
    app::state::{Page, PeeHole},
    components::item_icon_mapper::svg_icon,
    models::{
        appearance::{AccentColor, AnimationSpeed, AppTheme},
        settings::Hotkey,
    },
    platform::appearance::system_accent_color,
    state::settings::{SettingToggle, SettingsState},
    theme::{PeeholeTheme, colors::ThemeColors},
};

use gpui::{Animation, AnimationExt, Context, IntoElement, Window, div, prelude::*, px, rgb};

const PANEL_RADIUS: f32 = 12.0;
const ROW_PADDING: f32 = 10.0;

fn separator(colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w_full()
        .h(px(1.0))
        .flex_shrink_0()
        .bg(colors.border.opacity(0.65))
}

fn section(
    title: &'static str,
    content: impl IntoElement,
    colors: ThemeColors,
) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .px_1()
                .text_xs()
                .text_color(colors.foreground_subtle)
                .child(title),
        )
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .rounded(px(PANEL_RADIUS))
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .overflow_hidden()
                .child(content),
        )
}

fn setting_label(
    title: &'static str,
    description: &'static str,
    colors: ThemeColors,
) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .w_full()
                .text_sm()
                .whitespace_normal()
                .text_color(colors.foreground)
                .child(title),
        )
        .child(
            div()
                .w_full()
                .text_xs()
                .whitespace_normal()
                .text_color(colors.foreground_muted)
                .child(description),
        )
}

fn toggle_switch(enabled: bool, colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w(px(36.0))
        .h(px(20.0))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .px(px(3.0))
        .bg(if enabled {
            colors.accent
        } else {
            colors.foreground_subtle.opacity(0.35)
        })
        .when(enabled, |el| el.justify_end())
        .when(!enabled, |el| el.justify_start())
        .child(
            div()
                .size(px(14.0))
                .flex_shrink_0()
                .rounded_full()
                .bg(rgb(0xffffff))
                .shadow_sm(),
        )
}

fn toggle_row(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    enabled: bool,
    on_toggle: impl Fn(&mut PeeHole, &mut Window, &mut Context<PeeHole>) + 'static,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    let colors = PeeholeTheme::global(cx).colors;

    div()
        .id(id)
        .w_full()
        .min_w_0()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap_3()
        .p(px(ROW_PADDING))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.surface_hover.opacity(0.5)))
        .active(move |style| style.bg(colors.surface_active))
        .child(setting_label(title, description, colors))
        .child(toggle_switch(enabled, colors))
        .on_click(cx.listener(move |this, _, window, cx| {
            on_toggle(this, window, cx);
            cx.notify();
        }))
}

fn theme_option(
    theme: AppTheme,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let (background, surface, foreground) = match theme {
        AppTheme::System => (0x777777, 0x999999, 0xeeeeee),
        AppTheme::Light => (0xf0f0f0, 0xffffff, 0x555555),
        AppTheme::Dark => (0x191919, 0x303030, 0xdddddd),
        AppTheme::Midnight => (0x10131c, 0x293246, 0xa5afc7),
        AppTheme::Oled => (0x000000, 0x202020, 0xdddddd),
    };

    div()
        .id(format!("theme-option-{}", theme.label()))
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(5.0))
        .cursor_pointer()
        .child(
            div()
                .w_full()
                .h(px(42.0))
                .relative()
                .rounded(px(7.0))
                .overflow_hidden()
                .bg(rgb(background))
                .border_1()
                .border_color(if selected {
                    colors.accent
                } else {
                    colors.border_hover
                })
                .p(px(5.0))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(div().w_full().h(px(4.0)).rounded_full().bg(rgb(foreground)))
                .child(
                    div()
                        .flex_1()
                        .w_full()
                        .flex()
                        .gap(px(3.0))
                        .children((0..2).map(|_| div().flex_1().rounded(px(3.0)).bg(rgb(surface)))),
                )
                .when(selected, |el| {
                    el.child(
                        div()
                            .absolute()
                            .bottom(px(3.0))
                            .right(px(3.0))
                            .size(px(14.0))
                            .rounded_full()
                            .bg(colors.accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg_icon("check")
                                    .size(px(10.0))
                                    .text_color(colors.accent_foreground),
                            ),
                    )
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(if selected {
                    colors.accent
                } else {
                    colors.foreground_muted
                })
                .child(theme.label()),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.settings.set_theme(theme, window, cx);
            cx.notify();
        }))
}

const CUSTOM_ACCENTS: &[u32] = &[
    0x6366f1, // Indigo
    0xa855f7, // Purple
    0xec4899, // Pink
    0xef4444, // Red
    0xf59e0b, // Amber
    0x22c55e, // Green
    0x14b8a6, // Teal
];

fn accent_option(
    index: usize,
    accent: AccentColor,
    selected: bool,
    color: u32,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let is_system = accent == AccentColor::System;

    // Choose a readable foreground for each swatch.
    let r = ((color >> 16) & 0xff) as f32;
    let g = ((color >> 8) & 0xff) as f32;
    let b = (color & 0xff) as f32;

    let brightness = r * 0.299 + g * 0.587 + b * 0.114;

    let foreground = rgb(if brightness > 160.0 {
        0x111111
    } else {
        0xffffff
    });

    div()
        .id(("accent-option", index))
        .size(px(26.0))
        .flex_shrink_0()
        .rounded_full()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if selected {
            colors.foreground
        } else {
            colors.border
        })
        .bg(rgb(color))
        .hover(move |style| style.border_color(colors.foreground))
        .when(selected || is_system, |el| {
            el.child(
                svg_icon(if selected { "check" } else { "monitor" })
                    .size(px(13.0))
                    .text_color(foreground),
            )
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.settings.set_accent(accent, window, cx);
            cx.notify();
        }))
}

fn appearance_settings(
    state: &SettingsState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let appearance = &state.settings.appearance;

    let system_accent = system_accent_color();

    section(
        "APPEARANCE",
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(ROW_PADDING))
            .child(div().text_sm().text_color(colors.foreground).child("Theme"))
            .child(
                div().w_full().flex().gap(px(5.0)).children(
                    AppTheme::ALL
                        .into_iter()
                        .map(|theme| theme_option(theme, appearance.theme == theme, cx)),
                ),
            )
            .child(separator(colors))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .text_color(colors.foreground)
                            .child("Accent colour"),
                    )
                    .child(div().text_xs().text_color(colors.foreground_subtle).child(
                        match appearance.accent {
                            AccentColor::System => "System",
                            AccentColor::Custom(_) => "Custom",
                        },
                    )),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .child(accent_option(
                        0,
                        AccentColor::System,
                        appearance.accent == AccentColor::System,
                        system_accent,
                        cx,
                    ))
                    .children(
                        CUSTOM_ACCENTS
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(index, color)| {
                                let accent = AccentColor::Custom(color);

                                accent_option(
                                    index + 1,
                                    accent,
                                    appearance.accent == accent,
                                    color,
                                    cx,
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(colors.foreground_subtle)
                    .child("System uses your Windows accent colour."),
            ),
        colors,
    )
}

fn animation_speed_option(
    speed: AnimationSpeed,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;

    let label = match speed {
        AnimationSpeed::Fast => "Fast",
        AnimationSpeed::Normal => "Normal",
        AnimationSpeed::Relaxed => "Relaxed",
    };

    div()
        .id(format!("animation-speed-{}", label))
        .flex_1()
        .min_w_0()
        .h(px(26.0))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_xs()
        .text_color(if selected {
            colors.foreground
        } else {
            colors.foreground_muted
        })
        .when(selected, |el| el.bg(colors.surface_active))
        .hover(move |style| style.bg(colors.surface_hover))
        .child(label)
        .on_click(cx.listener(move |this, _, window, cx| {
            this.settings.set_animation_speed(speed, window, cx);

            cx.notify();
        }))
}

fn animation_settings(
    state: &SettingsState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(160);

    let appearance = &state.settings.appearance;

    let mut content = div().w_full().flex().flex_col().child(toggle_row(
        "animations-enabled",
        "Animations",
        "Smooth interface transitions.",
        appearance.animations,
        |this, window, cx| {
            this.settings.toggle_animations(window, cx);
        },
        cx,
    ));

    if appearance.animations {
        let options = div()
            .id("animation-speed-options")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(ROW_PADDING))
            .child(
                div()
                    .text_sm()
                    .text_color(colors.foreground)
                    .child("Animation speed"),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .rounded(px(8.0))
                    .bg(colors.background.opacity(0.7))
                    .p(px(3.0))
                    .gap(px(2.0))
                    .children(
                        [
                            AnimationSpeed::Fast,
                            AnimationSpeed::Normal,
                            AnimationSpeed::Relaxed,
                        ]
                        .into_iter()
                        .map(|speed| {
                            animation_speed_option(speed, appearance.animation_speed == speed, cx)
                        }),
                    ),
            )
            .when(!theme_animations_enabled(cx), |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child("Animations are disabled by Windows."),
                )
            });

        let options = if duration.is_zero() {
            options.into_any_element()
        } else {
            options
                .with_animation(
                    "animation-options-enter",
                    Animation::new(duration),
                    |element, progress| element.opacity(ease_out(progress)),
                )
                .into_any_element()
        };

        content = content.child(separator(colors)).child(options);
    }

    section("ANIMATIONS", content, colors)
}

fn theme_animations_enabled(cx: &Context<PeeHole>) -> bool {
    PeeholeTheme::global(cx).animations_enabled
}

struct ToggleDefinition {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    setting: SettingToggle,
}

const WINDOW_SETTINGS: &[ToggleDefinition] = &[
    ToggleDefinition {
        id: "default-pin",
        title: "Always on top by default",
        description: "Keep Peehole above other windows on startup.",
        setting: SettingToggle::DefaultPin,
    },
    ToggleDefinition {
        id: "close-to-quit",
        title: "Close to quit",
        description: "Exit instead of minimizing to the system tray.",
        setting: SettingToggle::CloseToQuit,
    },
    ToggleDefinition {
        id: "spawn-near-cursor",
        title: "Spawn near cursor",
        description: "Open near your mouse pointer.",
        setting: SettingToggle::SpawnNearCursor,
    },
    ToggleDefinition {
        id: "spawn-compact",
        title: "Spawn in compact mode",
        description: "Open in a smaller window with a compact list layout.",
        setting: SettingToggle::SpawnCompact,
    },
];

fn window_settings(state: &SettingsState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    section(
        "WINDOW",
        div().w_full().min_w_0().flex().flex_col().children(
            WINDOW_SETTINGS
                .iter()
                .enumerate()
                .map(|(index, definition)| {
                    let setting = definition.setting;

                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .when(index > 0, |el| el.child(separator(colors)))
                        .child(toggle_row(
                            definition.id,
                            definition.title,
                            definition.description,
                            state.is_enabled(setting),
                            move |this, _, _| {
                                this.settings.toggle(setting);
                            },
                            cx,
                        ))
                }),
        ),
        colors,
    )
}

fn hotkey_option(
    hotkey: Hotkey,
    index: usize,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let keys: &[&str] = match hotkey {
        Hotkey::CtrlShiftSpace => &["Ctrl", "Shift", "Space"],
        Hotkey::CtrlAltSpace => &["Ctrl", "Alt", "Space"],
        Hotkey::CtrlAltP => &["Ctrl", "Alt", "P"],
    };

    div()
        .id(("hotkey-option", index))
        .w_full()
        .min_w_0()
        .h(px(34.0))
        .px_2()
        .rounded(px(7.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(4.0))
        .border_1()
        .border_color(if selected {
            colors.accent.opacity(0.5)
        } else {
            colors.border
        })
        .bg(if selected {
            colors.selection
        } else {
            colors.background.opacity(0.5)
        })
        .hover(move |style| style.bg(colors.surface_hover))
        .children(keys.iter().copied().map(|key| {
            div()
                .h(px(21.0))
                .min_w(px(20.0))
                .px(px(5.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(colors.border_hover)
                .bg(colors.surface_active)
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(colors.foreground)
                .child(key)
        }))
        .child(div().flex_1())
        .when(selected, |el| {
            el.child(svg_icon("check").size(px(14.0)).text_color(colors.accent))
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.settings.change_hotkey(hotkey, window);
            cx.notify();
        }))
}

fn keyboard_settings(state: &SettingsState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;
    let settings = &state.settings;

    let registered = state.hotkey_registered;

    let status_color = if registered {
        colors.success
    } else {
        colors.danger
    };

    section(
        "KEYBOARD",
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(toggle_row(
                "hotkey-enabled",
                "Global hotkey",
                "Show or hide Peehole from anywhere.",
                settings.hotkey_enabled,
                |this, window, _| {
                    this.settings.toggle_hotkey(window);
                },
                cx,
            ))
            .when(settings.hotkey_enabled, |el| {
                el.child(separator(colors)).child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .p(px(ROW_PADDING))
                        .child(
                            div()
                                .text_sm()
                                .text_color(colors.foreground)
                                .child("Toggle Peehole"),
                        )
                        .children(Hotkey::ALL.into_iter().enumerate().map(|(index, hotkey)| {
                            hotkey_option(hotkey, index, settings.hotkey == hotkey, cx)
                        }))
                        .child(
                            div()
                                .mt_1()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .child(div().size(px(6.0)).rounded_full().bg(status_color))
                                .child(div().text_xs().text_color(status_color).child(
                                    if registered {
                                        "Shortcut registered"
                                    } else {
                                        "Shortcut not registered"
                                    },
                                )),
                        ),
                )
            }),
        colors,
    )
}

fn settings_header(cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    div()
        .w_full()
        .h(px(44.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px_3()
        .child(
            div()
                .id("back-button")
                .size(px(28.0))
                .rounded(px(7.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |style| style.bg(colors.surface_hover))
                .child(
                    svg_icon("chevron-left")
                        .size(px(18.0))
                        .text_color(colors.foreground_muted),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.current_page = Page::Home;
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_lg()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(colors.foreground)
                .child("Settings"),
        )
}

fn settings_error(error: String, colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .items_start()
        .gap_2()
        .p_3()
        .rounded(px(10.0))
        .border_1()
        .border_color(colors.danger.opacity(0.25))
        .bg(colors.danger.opacity(0.10))
        .child(
            svg_icon("circle-alert")
                .size(px(15.0))
                .text_color(colors.danger),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .text_xs()
                .text_color(colors.danger)
                .child(error),
        )
}

fn settings_footer(colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .px_1()
        .py_2()
        .text_xs()
        .text_color(colors.foreground_subtle)
        .child(crate::version::APP_NAME)
        .child(format!("v{}", crate::version::APP_VERSION))
}

pub fn settings_page(state: &SettingsState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(200);

    let content = div()
        .id("settings-content")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .px_3()
        .pt_1()
        .pb_3()
        .gap(px(14.0))
        .child(appearance_settings(state, cx))
        .child(animation_settings(state, cx))
        .child(window_settings(state, cx))
        .child(keyboard_settings(state, cx))
        .when_some(state.settings_error.clone(), |el, error| {
            el.child(settings_error(error, colors))
        })
        .child(settings_footer(colors));

    let content = if duration.is_zero() {
        content.into_any_element()
    } else {
        content
            .with_animation(
                "settings-page-enter",
                Animation::new(duration),
                |element, progress| {
                    let progress = ease_out(progress);

                    element
                        .relative()
                        .top(px(6.0 * (1.0 - progress)))
                        .opacity(progress)
                },
            )
            .into_any_element()
    };

    div()
        .id("settings-page")
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(settings_header(cx))
        .child(
            div()
                .id("settings-scroll")
                .w_full()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .child(content),
        )
}

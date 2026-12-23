use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder};

use crate::{
    app::state::PeeHole,
    components::{section::section, separator::separator, settings::toggle_row::toggle_row},
    state::settings::{SettingToggle, SettingsState},
    theme::PeeholeTheme,
};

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

pub fn window_settings(
    state: &SettingsState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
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
                            move |this, _, cx| {
                                this.toggle_setting(setting, cx);
                            },
                            cx,
                        ))
                }),
        ),
        colors,
    )
}

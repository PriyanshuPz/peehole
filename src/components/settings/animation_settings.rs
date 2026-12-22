use gpui::{
    Animation, AnimationExt, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::{
    animation::ease_out,
    app::state::PeeHole,
    components::{section::section, separator::separator, settings::toggle_row::toggle_row},
    models::appearance::AnimationSpeed,
    state::settings::SettingsState,
    theme::PeeholeTheme,
};

const ROW_PADDING: f32 = 10.0;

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

fn theme_animations_enabled(cx: &Context<PeeHole>) -> bool {
    PeeholeTheme::global(cx).animations_enabled
}

pub fn animation_settings(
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

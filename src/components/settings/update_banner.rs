use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};

use crate::{
    app::state::{Page, PeeHole},
    components::item_icon_mapper::svg_icon,
    state::updates::UpdatesState,
    theme::PeeholeTheme,
    updater::state::UpdateState,
};

pub fn update_banner(
    updates: &UpdatesState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let status = &updates.status;
    let cancelling = updates.is_cancelled();

    let (icon, title, description, progress) = match status {
        UpdateState::Available(update) => (
            "arrow-up-circle",
            "Update available",
            if updates.is_installed() {
                format!("PeeHole v{} is now available.", update.version,)
            } else {
                format!("PeeHole v{} is available on GitHub.", update.version,)
            },
            None,
        ),

        UpdateState::Downloading {
            update,
            downloaded,
            total,
        } => {
            let progress = status.progress().unwrap_or(0.0);

            (
                "download",
                if cancelling {
                    "Cancelling download"
                } else {
                    "Downloading update"
                },
                format!(
                    "v{} · {:.1} / {:.1} MB · {:.0}%",
                    update.version,
                    *downloaded as f64 / 1_048_576.0,
                    *total as f64 / 1_048_576.0,
                    progress * 100.0,
                ),
                Some(progress),
            )
        }

        UpdateState::Verifying { update } => (
            "shield-check",
            if cancelling {
                "Cancelling verification"
            } else {
                "Verifying update"
            },
            if cancelling {
                "Waiting for verification to stop.".to_string()
            } else {
                format!("Verifying PeeHole v{}.", update.version,)
            },
            status.progress(),
        ),

        UpdateState::ReadyToInstall { update, .. } => (
            "circle-check",
            "Update downloaded",
            if updates.is_installed() {
                format!("PeeHole v{} is ready to install.", update.version,)
            } else {
                format!("PeeHole v{} requires manual installation.", update.version,)
            },
            None,
        ),

        UpdateState::Installing => (
            "download",
            "Installing update",
            "Preparing and launching the installer.".to_string(),
            None,
        ),

        UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate => {
            return div().into_any_element();
        }
    };

    div()
        .id("update-banner")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .rounded(px(10.0))
        .border_1()
        .border_color(colors.accent.opacity(0.25))
        .bg(colors.accent.opacity(0.08))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.accent.opacity(0.14)))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(34.0))
                        .flex_shrink_0()
                        .rounded(px(8.0))
                        .bg(colors.accent.opacity(0.12))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon(icon).size(px(19.0)).text_color(colors.accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors.foreground)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .whitespace_normal()
                                .text_color(colors.foreground_muted)
                                .child(description),
                        ),
                )
                .child(
                    svg_icon("chevron-right")
                        .size(px(16.0))
                        .flex_shrink_0()
                        .text_color(colors.foreground_muted),
                ),
        )
        .when_some(progress, |element, progress| {
            element.child(
                div()
                    .w_full()
                    .h(px(4.0))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(colors.accent.opacity(0.12))
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(progress))
                            .rounded_full()
                            .bg(colors.accent),
                    ),
            )
        })
        .on_click(cx.listener(|this, _, _, cx| {
            this.current_page = Page::About;
            cx.notify();
        }))
        .into_any_element()
}

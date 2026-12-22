use gpui::{Animation, AnimationExt, Context, FontWeight, IntoElement, div, prelude::*, px};

use crate::{
    animation::ease_out,
    app::state::{Page, PeeHole},
    components::item_icon_mapper::svg_icon,
    state::updates::UpdatesState,
    theme::{PeeholeTheme, colors::ThemeColors},
    updater::state::UpdateState,
};

const REPOSITORY: &str = "https://github.com/priyanshupz/peehole";

const BUG_REPORT_URL: &str =
    "https://github.com/priyanshupz/peehole/issues/new?template=bug_report.yml";

const FEATURE_REQUEST_URL: &str =
    "https://github.com/priyanshupz/peehole/issues/new?template=feature_request.yml";

fn about_header(cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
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
                .id("about-back-button")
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
                    this.current_page = Page::Settings;
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.foreground)
                .child("About"),
        )
}

fn app_information(colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .py_5()
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.foreground)
                .child(crate::version::APP_NAME),
        )
        .child(
            div()
                .text_xs()
                .text_color(colors.foreground_muted)
                .child(format!("Version {}", crate::version::APP_VERSION)),
        )
        .child(
            div()
                .w_full()
                .text_sm()
                .text_center()
                .whitespace_normal()
                .text_color(colors.foreground_subtle)
                .child("A quick-access desktop shelf for files and text."),
        )
}

fn section_title(title: &'static str, colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colors.foreground_muted)
        .px_1()
        .child(title)
}

fn action_button(
    id: &'static str,
    label: &'static str,
    enabled: bool,
    primary: bool,
    on_click: impl Fn(&mut PeeHole, &mut gpui::Window, &mut Context<PeeHole>) + 'static,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    let colors = PeeholeTheme::global(cx).colors;

    div()
        .id(id)
        .w_full()
        .min_h(px(34.0))
        .rounded(px(7.0))
        .flex()
        .items_center()
        .justify_center()
        .px_3()
        .py_2()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .when(primary, |el| {
            el.bg(colors.accent).text_color(colors.accent_foreground)
        })
        .when(!primary, |el| {
            el.border_1()
                .border_color(colors.foreground_muted.opacity(0.20))
                .text_color(colors.foreground)
        })
        .when(!enabled, |el| el.opacity(0.45))
        .when(enabled, |el| {
            el.cursor_pointer()
                .hover(move |style| {
                    if primary {
                        style.bg(colors.accent.opacity(0.85))
                    } else {
                        style.bg(colors.surface_hover)
                    }
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_click(this, window, cx);
                }))
        })
        .child(label)
}

fn update_progress_bar(progress: f32, colors: ThemeColors) -> impl IntoElement + use<> {
    let progress = progress.clamp(0.0, 1.0);

    div()
        .w_full()
        .h(px(5.0))
        .rounded_full()
        .overflow_hidden()
        .bg(colors.foreground_muted.opacity(0.12))
        .child(
            div()
                .h_full()
                .w(gpui::relative(progress))
                .rounded_full()
                .bg(colors.accent),
        )
}

fn update_actions(
    status: &UpdateState,
    cancelling: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let container = div().w_full().flex().flex_col().gap_2();

    match status {
        UpdateState::Idle | UpdateState::UpToDate | UpdateState::Failed(_) => {
            container.child(action_button(
                "about-check-updates",
                "Check for updates",
                true,
                false,
                |this, _, cx| {
                    this.check_updates(cx);
                },
                cx,
            ))
        }

        UpdateState::Checking => container.child(action_button(
            "about-checking-updates",
            "Checking...",
            false,
            false,
            |_, _, _| {},
            cx,
        )),

        UpdateState::Available(_) => container
            .child(action_button(
                "about-download-update",
                "Download update",
                true,
                true,
                |this, _, cx| {
                    this.download_update(cx);
                },
                cx,
            ))
            .child(action_button(
                "about-view-release",
                "View release notes",
                true,
                false,
                |this, _, _| {
                    this.open_release_notes();
                },
                cx,
            )),

        UpdateState::Downloading { .. } => container.child(action_button(
            "about-cancel-download",
            if cancelling {
                "Cancelling..."
            } else {
                "Cancel download"
            },
            !cancelling,
            false,
            |this, _, cx| {
                this.cancel_update_download(cx);
            },
            cx,
        )),

        UpdateState::Verifying { .. } => container.child(action_button(
            "about-verifying-update",
            "Verifying...",
            false,
            false,
            |_, _, _| {},
            cx,
        )),

        UpdateState::ReadyToInstall { .. } => {
            use crate::updater::installation::{InstallationType, detect_installation};

            let installed = matches!(detect_installation(), InstallationType::Installed { .. });

            container
                .child(action_button(
                    "about-install-update",
                    if installed {
                        "Install and restart"
                    } else {
                        "Download portable update"
                    },
                    true,
                    true,
                    move |this, _, cx| {
                        if installed {
                            this.install_update(cx);
                        } else {
                            this.open_release_notes();
                        }
                    },
                    cx,
                ))
                .child(action_button(
                    "about-view-release",
                    "View release notes",
                    true,
                    false,
                    |this, _, _| {
                        this.open_release_notes();
                    },
                    cx,
                ))
        }

        UpdateState::Installing => container.child(action_button(
            "about-installing-update",
            "Installing...",
            false,
            true,
            |_, _, _| {},
            cx,
        )),
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let bytes = bytes as f64;

    if bytes >= GB {
        format!("{:.2} GB", bytes / GB)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes / MB)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes / KB)
    } else {
        format!("{bytes:.0} B")
    }
}
fn update_section(
    status: &UpdateState,
    cancelling: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let (icon, title, description, color) = match status {
        UpdateState::Idle => (
            "refresh-cw",
            "Check for updates",
            "Check if a newer version is available.".to_string(),
            colors.foreground_muted,
        ),

        UpdateState::Checking => (
            "refresh-cw",
            "Checking for updates",
            "Connecting to GitHub...".to_string(),
            colors.foreground_muted,
        ),

        UpdateState::UpToDate => (
            "circle-check",
            "You're up to date",
            "You're running the latest version.".to_string(),
            colors.foreground_muted,
        ),

        UpdateState::Available(update) => (
            "arrow-up-circle",
            "Update available",
            format!(
                "PeeHole v{} is available. Download size: {}.",
                update.version,
                format_bytes(update.installer.size),
            ),
            colors.accent,
        ),

        UpdateState::Downloading {
            update,
            downloaded,
            total,
        } => (
            "download",
            if cancelling {
                "Cancelling download"
            } else {
                "Downloading update"
            },
            format!(
                "PeeHole v{} · {} of {}",
                update.version,
                format_bytes(*downloaded),
                format_bytes(*total),
            ),
            colors.accent,
        ),

        UpdateState::Verifying { update } => (
            "shield-check",
            "Verifying update",
            format!("Checking the integrity of PeeHole v{}.", update.version,),
            colors.accent,
        ),

        UpdateState::ReadyToInstall { update, .. } => (
            "circle-check",
            "Update downloaded",
            format!(
                "PeeHole v{} has been downloaded and its checksum verified.",
                update.version,
            ),
            colors.accent,
        ),

        UpdateState::Installing => (
            "download",
            "Installing update",
            "PeeHole will restart after installation.".to_string(),
            colors.accent,
        ),

        UpdateState::Failed(error) => (
            "circle-alert",
            "Update failed",
            error.clone(),
            colors.danger,
        ),
    };

    let progress = match status {
        UpdateState::Downloading { .. } => status.progress(),
        UpdateState::Verifying { .. } => Some(1.0),
        _ => None,
    };

    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_3()
        .child(section_title("Software updates", colors))
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .rounded(px(10.0))
                .border_1()
                .border_color(colors.foreground_muted.opacity(0.15))
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .items_start()
                        .gap_3()
                        .child(
                            svg_icon(icon)
                                .size(px(22.0))
                                .flex_shrink_0()
                                .text_color(color),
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
                        ),
                )
                .when_some(progress, |el, progress| {
                    el.child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(update_progress_bar(progress, colors))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_xs()
                                    .text_color(colors.foreground_muted)
                                    .child(if cancelling {
                                        "Cancelling..."
                                    } else if matches!(status, UpdateState::Verifying { .. }) {
                                        "Verifying checksum..."
                                    } else {
                                        "Downloading..."
                                    })
                                    .child(format!("{:.0}%", progress * 100.0,)),
                            ),
                    )
                })
                .child(update_actions(status, cancelling, cx)),
        )
}

fn support_row(
    id: &'static str,
    icon: &'static str,
    title: &'static str,
    url: impl Into<String>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    let colors = PeeholeTheme::global(cx).colors;
    let url = url.into();

    div()
        .id(id)
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_3()
        .rounded(px(7.0))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.surface_hover))
        .child(
            svg_icon(icon)
                .size(px(17.0))
                .flex_shrink_0()
                .text_color(colors.foreground_muted),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_sm()
                .text_color(colors.foreground)
                .child(title),
        )
        .child(
            svg_icon("chevron-right")
                .size(px(15.0))
                .flex_shrink_0()
                .text_color(colors.foreground_subtle),
        )
        .on_click(cx.listener(move |_, _, _, _| {
            if let Err(error) = open::that_detached(&url) {
                eprintln!("Failed to open URL: {error}");
            }
        }))
}

fn support_section(cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .child(section_title("Support", colors))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .rounded(px(10.0))
                .border_1()
                .border_color(colors.foreground_muted.opacity(0.15))
                .p_1()
                .child(support_row(
                    "about-report-bug",
                    "bug",
                    "Report a bug",
                    BUG_REPORT_URL,
                    cx,
                ))
                .child(support_row(
                    "about-feature-request",
                    "message-square",
                    "Request a feature",
                    FEATURE_REQUEST_URL,
                    cx,
                ))
                .child(support_row(
                    "about-release-notes",
                    "file-text",
                    "Release notes",
                    format!("{REPOSITORY}/releases"),
                    cx,
                ))
                .child(support_row(
                    "about-repository",
                    "github",
                    "GitHub repository",
                    REPOSITORY,
                    cx,
                ))
                .child(support_row(
                    "about-website",
                    "globe",
                    "Website",
                    "https://p8labs.in",
                    cx,
                )),
        )
}

fn about_footer(colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .py_3()
        .text_xs()
        .text_color(colors.foreground_subtle)
        .child("Developed by P8labs")
        .child("Made with Rust")
}

pub fn about_page(updates: &UpdatesState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let cancelling = updates
        .cancellation
        .as_ref()
        .is_some_and(|token| token.load(std::sync::atomic::Ordering::Relaxed));
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(200);

    let content = div()
        .id("about-content")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .px_3()
        .pt_1()
        .pb_3()
        .gap(px(14.0))
        .child(app_information(colors))
        .child(update_section(&updates.status, cancelling, cx))
        .child(support_section(cx))
        .child(about_footer(colors));

    let content = if duration.is_zero() {
        content.into_any_element()
    } else {
        content
            .with_animation(
                "about-page-enter",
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
        .id("about-page")
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(about_header(cx))
        .child(
            div()
                .id("about-scroll")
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

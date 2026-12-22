use gpui::{Animation, AnimationExt, Context, FontWeight, IntoElement, div, prelude::*, px};

use crate::{
    animation::ease_out,
    app::state::{Page, PeeHole},
    components::item_icon_mapper::svg_icon,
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

fn update_section(status: &UpdateState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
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
            "Checking for updates...",
            "Connecting to GitHub.".to_string(),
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
            format!("Version {} is available.", update.version),
            colors.accent,
        ),

        UpdateState::Failed(error) => (
            "circle-alert",
            "Couldn't check for updates",
            error.clone(),
            colors.danger,
        ),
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
                .when(matches!(status, UpdateState::Available(_)), |el| {
                    el.child(action_button(
                        "about-view-release",
                        "View release",
                        true,
                        true,
                        |this, _, _| {
                            this.open_release_notes();
                        },
                        cx,
                    ))
                })
                .child(action_button(
                    "about-check-updates",
                    if status.is_busy() {
                        "Checking..."
                    } else {
                        "Check for updates"
                    },
                    !status.is_busy(),
                    false,
                    |this, _, cx| {
                        this.check_updates(cx);
                    },
                    cx,
                )),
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

pub fn about_page(status: &UpdateState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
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
        .child(update_section(status, cx))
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

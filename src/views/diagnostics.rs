use gpui::{Animation, AnimationExt, Context, IntoElement, div, prelude::*, px, rgb};

use crate::{
    animation::ease_out,
    app::state::{Page, PeeHole},
    components::item_icon_mapper::svg_icon,
    diagnostics::{DiagnosticInfo, is_logging_active},
    theme::{PeeholeTheme, colors::ThemeColors},
};

fn diagnostics_header(cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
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
                .id("diagnostics-back")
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
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(colors.foreground)
                .child("Diagnostics"),
        )
}

fn section_title(title: &'static str, colors: ThemeColors) -> impl IntoElement {
    div()
        .px_1()
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(colors.foreground)
        .child(title)
}

fn section_divider(colors: ThemeColors) -> impl IntoElement {
    div().w_full().h(px(1.0)).bg(colors.surface_hover)
}

fn detail_row(
    label: &'static str,
    value: impl Into<String>,
    colors: ThemeColors,
) -> impl IntoElement {
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_1()
        .py_2()
        .child(
            div()
                .text_sm()
                .text_color(colors.foreground_muted)
                .child(label),
        )
        .child(
            div()
                .text_sm()
                .text_color(colors.foreground)
                .child(value.into()),
        )
}

fn action_row(
    id: &'static str,
    icon: &'static str,
    title: &'static str,
    description: &'static str,
    trailing_icon: &'static str,
    colors: ThemeColors,
    on_click: impl Fn(&mut PeeHole, &mut Context<PeeHole>) + 'static,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id(id)
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap_3()
        .p_2()
        .rounded(px(8.0))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.surface_hover))
        .child(
            svg_icon(icon)
                .size(px(18.0))
                .text_color(colors.foreground_muted),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_sm().text_color(colors.foreground).child(title))
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child(description),
                ),
        )
        .child(
            svg_icon(trailing_icon)
                .size(px(14.0))
                .text_color(colors.foreground_muted),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this, cx);
        }))
}

fn application_information(colors: ThemeColors) -> impl IntoElement {
    let info = DiagnosticInfo::collect();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_1()
        .child(section_title("Application information", colors))
        .child(detail_row("Version", info.version, colors))
        .child(detail_row("Platform", "Windows", colors))
        .child(detail_row("Architecture", info.architecture, colors))
        .child(detail_row("Build type", info.build_type, colors))
}

fn logging_section(colors: ThemeColors, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let active = is_logging_active();

    let status_color = if active {
        rgb(0x22c55e).into()
    } else {
        colors.danger
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_1()
        .child(section_title("Logging", colors))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .px_1()
                .py_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(colors.foreground_muted)
                        .child("Status"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().size(px(7.0)).rounded_full().bg(status_color))
                        .child(
                            div()
                                .text_sm()
                                .text_color(colors.foreground)
                                .child(if active { "Initialized" } else { "Unavailable" }),
                        ),
                ),
        )
        .child(detail_row("Rotation", "Daily", colors))
        .child(detail_row("Log retention", "7 files", colors))
        .child(action_row(
            "diagnostics-open-logs",
            "folder-open",
            "Open logs folder",
            "View application activity and errors",
            "chevron-right",
            colors,
            |this, cx| {
                this.open_logs_folder(cx);
            },
            cx,
        ))
        .child(action_row(
            "diagnostics-open-crashes",
            "file-warning",
            "Open crash reports",
            "View reports from unexpected crashes",
            "chevron-right",
            colors,
            |this, cx| {
                this.open_crashes_folder(cx);
            },
            cx,
        ))
}

fn support_section(colors: ThemeColors, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_1()
        .child(section_title("Support", colors))
        .child(action_row(
            "diagnostics-copy",
            "copy",
            "Copy diagnostic information",
            "Version and system information",
            "chevron-right",
            colors,
            |this, cx| {
                this.copy_diagnostic_info(cx);
            },
            cx,
        ))
        .child(action_row(
            "diagnostics-report",
            "bug",
            "Report an issue",
            "Report a problem on GitHub",
            "external-link",
            colors,
            |this, cx| {
                this.report_bug(cx);
            },
            cx,
        ))
}

pub fn diagnostics_page(cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(200);

    let content = div()
        .id("diagnostics-content")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .px_3()
        .pt_1()
        .pb_3()
        .gap(px(14.0))
        .child(application_information(colors))
        .child(section_divider(colors))
        .child(logging_section(colors, cx))
        .child(section_divider(colors))
        .child(support_section(colors, cx))
        .child(
            div()
                .w_full()
                .px_2()
                .py_3()
                .text_xs()
                .text_center()
                .text_color(colors.foreground_subtle)
                .child(
                    "Logs and crash reports are stored locally \
                     and are never automatically uploaded.",
                ),
        );

    let content = if duration.is_zero() {
        content.into_any_element()
    } else {
        content
            .with_animation(
                "diagnostics-page-enter",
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
        .id("diagnostics-page")
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(diagnostics_header(cx))
        .child(
            div()
                .id("diagnostics-scroll")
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

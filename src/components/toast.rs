use gpui::{
    Animation, AnimationExt, Context, Hsla, IntoElement, div, ease_out_quint, prelude::*, px, rgb,
};

use crate::{
    app::state::PeeHole,
    components::item_icon_mapper::svg_icon,
    models::toast::{Toast, ToastKind},
    theme::PeeholeTheme,
};

fn toast_color(kind: ToastKind, danger: Hsla, accent: Hsla) -> Hsla {
    match kind {
        ToastKind::Success => rgb(0x22c55e).into(),
        ToastKind::Error => danger,
        ToastKind::Warning => rgb(0xeab308).into(),
        ToastKind::Info => accent,
    }
}

fn toast_item(toast: &Toast, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = &theme.colors;

    let id = toast.id;
    let kind = toast.kind;

    let color = toast_color(kind, colors.danger, colors.accent);

    let title = toast.title.clone();
    let description = toast.description.clone();

    let foreground = colors.foreground;
    let muted = colors.foreground_muted;
    let hover = colors.surface_hover;

    let background = Hsla {
        a: 1.0,
        ..colors.surface_hover
    };

    let icon_background = Hsla { a: 0.12, ..color };

    let border = Hsla {
        a: 0.25,
        ..colors.foreground_subtle
    };

    let duration = theme.duration(220);

    let item = div()
        .id(format!("toast-{id}"))
        .relative()
        .w_full()
        .flex()
        .items_start()
        .gap_3()
        .p_3()
        .rounded_lg()
        .bg(background)
        .border_1()
        .border_color(border)
        .shadow_md()
        .child(
            div()
                .size(px(32.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .bg(icon_background)
                .child(svg_icon(kind.icon()).size(px(18.0)).text_color(color)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .min_h(px(32.0))
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(foreground)
                        .child(title),
                )
                .when_some(description, |element, text| {
                    element.child(div().text_xs().text_color(muted).child(text))
                }),
        )
        .child(
            div()
                .id(format!("dismiss-toast-{id}"))
                .size(px(22.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .cursor_pointer()
                .text_color(muted)
                .hover(move |style| style.bg(hover).text_color(foreground))
                .child(svg_icon("x").size(px(12.0)).text_color(muted))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.dismiss_toast(id, cx);
                })),
        );

    div()
        .id(format!("toast-animation-wrapper-{id}"))
        .w_full()
        .child(item.with_animation(
            format!("toast-enter-{id}"),
            Animation::new(duration).with_easing(ease_out_quint()),
            |element, delta| element.opacity(delta).top(px(10.0 * (1.0 - delta))),
        ))
}

pub fn toast_container(toasts: &[Toast], cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    div()
        .absolute()
        .bottom(px(12.0))
        .left(px(12.0))
        .right(px(12.0))
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .children(
            toasts
                .iter()
                .map(|toast| div().w_full().max_w(px(420.0)).child(toast_item(toast, cx)))
                .collect::<Vec<_>>(),
        )
}

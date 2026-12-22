use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px,
};

use crate::{
    app::state::PeeHole,
    components::settings::{settings_label::setting_label, toggle_switch::toggle_switch},
    theme::PeeholeTheme,
};

const ROW_PADDING: f32 = 10.0;

pub fn toggle_row(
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

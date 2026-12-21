use gpui::{
    AnyElement, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, px,
};

use crate::{
    models::{
        item::{Item, ItemContent},
        item_kind::ItemKind,
    },
    theme::colors::ThemeColors,
};

pub fn quick_look_content(item: &Item, colors: ThemeColors, is_dark: bool) -> AnyElement {
    match &item.content {
        ItemContent::Text { text } => div()
            .id("quick-look-text")
            .size_full()
            .overflow_y_scroll()
            .p_4()
            .text_sm()
            .child(text.clone())
            .into_any_element(),

        ItemContent::File { path } => {
            if !path.exists() {
                return div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child("File no longer exists")
                    .into_any_element();
            }

            match item.kind() {
                ItemKind::Image => img(path.clone())
                    .size_full()
                    .object_fit(ObjectFit::Contain)
                    .into_any_element(),

                _ => div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(
                        div()
                            .w(px(160.))
                            .h(px(160.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(item.thumbnail(colors, is_dark)),
                    )
                    .child(div().text_sm().child(item.display_label()))
                    .child(div().text_xs().child(path.to_string_lossy().into_owned()))
                    .into_any_element(),
            }
        }
    }
}

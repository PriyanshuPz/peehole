// use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px, rgba};
// use uuid::Uuid;

// #[derive(Clone)]
// pub struct DragItem {
//     pub id: Uuid,
//     pub label: String,
// }

// impl Render for DragItem {
//     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//         div()
//             .w(px(110.0))
//             .p_3()
//             .rounded_lg()
//             .bg(rgba(0x303030DD))
//             .shadow_md()
//             .child(self.label.clone())
//     }
// }

use crate::ui::dir_tree::FileTreeView;
use gpui_kit::component::TitleBar;
use gpui_kit::*;
use std::path::PathBuf;

pub struct App {
    file_tree: Entity<FileTreeView>,
}

impl App {
    pub fn new(root_path: PathBuf, cx: &mut Context<Self>) -> Self {
        let file_tree = cx.new(|_cx| FileTreeView::new(root_path));
        Self { file_tree }
    }
}
impl Render for App {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x18191c))
            .child(TitleBar::new().child(div().child("APane")))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .w(px(280.0))
                            .h_full()
                            .border_r_1()
                            .border_color(rgb(0x2b2d30))
                            .child(self.file_tree.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .p(px(16.0))
                            .text_color(rgb(0xd4d4d4))
                            .child("Main Content"),
                    ),
            )
    }
}

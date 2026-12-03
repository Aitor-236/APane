mod app;
mod ui;
use app::App;
use gpui_kit::*;
use std::path::PathBuf;

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        open_window(WindowOptions::default(), cx, |_, cx| {
            let root_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            cx.new(|cx| App::new(root_path.clone(), cx))
        })
        .expect("Failed to open window");
    });
}

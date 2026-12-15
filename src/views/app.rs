use std::{
    collections::VecDeque,
    env, fs,
    path::{Path, PathBuf},
};

use gpui_kit::{
    AsyncApp, WeakEntity,
    base::Disableable,
    component::{
        Icon, IconName, Sizable,
        button::{Button, ButtonVariants},
    },
    div,
    prelude::*,
    px, rgb, text,
};
use rfd::AsyncFileDialog;
use tracing::{debug, error};
#[derive(Debug, Default)]
struct Music {
    pub title: String,
    pub path: PathBuf,
}
#[derive(Default)]
pub struct AppView {
    searching: bool,
    current_music: Option<Music>,
    next: VecDeque<Music>,
    prev: Vec<Music>,
}
impl AppView {
    fn select_dir(&mut self, cx: &mut Context<Self>) {
        self.searching = true;
        let mut home_path: PathBuf = PathBuf::from("");
        if let Some(path) = env::home_dir() {
            home_path = path;
        }
        debug!("{:#?}", home_path);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let dir = AsyncFileDialog::new()
                .set_directory(home_path)
                .pick_folder()
                .await;
            debug!("{:#?}", dir);
            if let Some(dir) = dir {
                let dir = dir.path();
                AppView::visit_dir(dir, cx, &this);
            }
            if let Err(err) = this.update_in(cx, |this, _window, cx| {
                this.current_music = this.next.pop_front();
                this.searching = false;
                cx.notify();
            }) {
                error!("Error updating 'searching' while file picking: {err}");
            };
        })
        .detach();
    }
    fn visit_dir(dir: &Path, cx: &mut AsyncApp, this: &WeakEntity<AppView>) {
        if dir.is_dir() {
            let Ok(read_dir) = fs::read_dir(dir) else {
                return;
            };
            for entry in read_dir {
                let Ok(entry) = entry else {
                    return;
                };
                let path = entry.path();
                let Some(extension) = path.extension() else {
                    continue;
                };
                if extension != "mp3" {
                    continue;
                }
                let mut title = String::from("");
                if let Ok(file_name) = entry.file_name().into_string() {
                    title = file_name;
                };
                let music = Music { title, path };
                if let Err(err) = this.update_in(cx, |this, _window, cx| {
                    this.next.push_back(music);
                    cx.notify();
                }) {
                    error!("Error updating 'musics' while file picking: {err}");
                };
            }
        }
    }
}
impl Render for AppView {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("root")
            .font_family("Noto Sans")
            .size_full()
            .flex()
            .flex_col()
            .p_4()
            .bg(rgb(0x151B23))
            .text_color(rgb(0xFFFFFF))
            .child(
                div()
                    .id("portrait")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("image-portrait")
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .rounded_lg()
                            .bg(rgb(0xFFFFFF)),
                    )
                    .child(div().id("music-title").flex().flex_row().child(
                        div().overflow_hidden().text_ellipsis().child(
                            if let Some(ref music) = self.current_music {
                                music.title.clone()
                            } else {
                                "-".to_string()
                            },
                        ),
                    )),
            )
            .child(
                div()
                    .id("controls")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .id("m-controls")
                            .flex()
                            .flex_row()
                            .w_full()
                            .gap_2()
                            .h(px(75.))
                            .child(
                                Button::new("back")
                                    .secondary()
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    .h_full()
                                    .icon(Icon::new(IconName::ChevronLeft))
                                    .large(),
                            )
                            .child(
                                Button::new("play")
                                    .secondary()
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    .h_full()
                                    .icon(Icon::new(IconName::Play))
                                    .large(),
                            )
                            .child(
                                Button::new("forward")
                                    .secondary()
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    .h_full()
                                    .icon(Icon::new(IconName::ChevronRight))
                                    .large(),
                            ),
                    ),
            )
            .child(
                div().id("footer").flex().flex_row().child(
                    Button::new("dir-picker")
                        .secondary()
                        .icon(Icon::new(IconName::Folder))
                        .label("Select directory...")
                        .on_click(cx.listener(|this, _event, _window, cx| {
                            this.select_dir(cx);
                        }))
                        .disabled(self.searching),
                ),
            )
    }
}

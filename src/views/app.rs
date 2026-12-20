use std::{
    collections::VecDeque,
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui_kit::{
    AsyncApp, Image, WeakEntity,
    base::Disableable,
    component::{
        Icon, IconName, Sizable,
        button::{Button, ButtonVariants},
    },
    div, img,
    prelude::*,
    px, rgb,
};
use lofty::{file::TaggedFileExt, read_from_path, tag::Accessor};
use rfd::AsyncFileDialog;
use rodio::MixerDeviceSink;
use tracing::{debug, error};

use crate::{entities::track::Track, services::audio_player::AudioPlayer};

pub struct AppView {
    searching: bool,
    current_music: Option<Track>,
    next: VecDeque<Track>,
    prev: Vec<Track>,
    _handler: MixerDeviceSink,
    audio_player: Arc<AudioPlayer>,
}
impl AppView {
    pub fn new() -> Self {
        let handler = rodio::DeviceSinkBuilder::open_default_sink().unwrap();
        let audio_player = AudioPlayer::new(&handler);
        audio_player.player.pause();
        Self {
            searching: false,
            current_music: None,
            next: VecDeque::new(),
            prev: Vec::new(),
            audio_player: Arc::new(audio_player),
            _handler: handler,
        }
    }
}

impl Default for AppView {
    fn default() -> Self {
        Self::new()
    }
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
                if let Err(err) = this.update(cx, |this, cx| {
                    this.clear_tracks();
                    cx.notify();
                }) {
                    error!("Error updating 'searching' while file picking: {err}");
                };
                let dir = dir.path();
                AppView::find_tracks(dir, cx, &this);

                if let Err(err) = this.update(cx, |this, cx| {
                    this.current_music = this.next.pop_front();
                    cx.notify();
                }) {
                    error!("Error updating 'searching' while file picking: {err}");
                };
            }
            if let Err(err) = this.update(cx, |this, cx| {
                this.searching = false;
                cx.notify();
            }) {
                error!("Error updating 'searching' while file picking: {err}");
            };
        })
        .detach();
    }
    fn play_current_track(&mut self, cx: &mut Context<Self>) {
        let Some(ref mut music) = self.current_music else {
            return;
        };
        let track_path = music.path.clone();
        let audio_player = Arc::clone(&self.audio_player);
        let play_task = cx.background_spawn(async move {
            audio_player.play_track(track_path);
        });
        cx.spawn(async |this, cx| {
            play_task.await;
            if let Err(err) = this.update(cx, |_this, cx| {
                cx.notify();
            }) {
                error!("Error notifying the when the track ends: {err}");
            };
        })
        .detach();
        cx.notify();
    }
    fn pause_current_track(&self) {
        self.audio_player.pause();
    }
    fn resume_current_track(&self) {
        self.audio_player.resume();
    }
    fn stop_current_track(&self) {
        self.audio_player.stop();
    }
    fn clear_tracks(&mut self) {
        self.audio_player.player.stop();
        self.current_music = None;
        self.next.clear();
        self.prev.clear();
    }
    fn find_tracks(dir: &Path, cx: &mut AsyncApp, this: &WeakEntity<AppView>) {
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
                let Ok(tagged_file) = read_from_path(&path) else {
                    continue;
                };
                let Some(id3v2) = tagged_file.primary_tag() else {
                    continue;
                };
                let picture = id3v2.pictures().first().map(|p| p.data().to_vec());
                let mut title = String::from("");
                if let Some(track_name) = id3v2.title() {
                    title = track_name.to_string();
                };
                let music = Track {
                    title,
                    picture,
                    path,
                };
                if let Err(err) = this.update(cx, |this, cx| {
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
        debug!("Empty: {}", self.audio_player.player.empty());
        debug!("Paused: {}", self.audio_player.player.is_paused());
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
                        img(Arc::new(Image::from_bytes(
                            gpui_kit::ImageFormat::Png,
                            if let Some(ref music) = self.current_music {
                                if let Some(ref picture) = music.picture {
                                    picture.to_vec()
                                } else {
                                    vec![]
                                }
                            } else {
                                vec![]
                            },
                        )))
                        .id("image-portrait")
                        .w_full()
                        .object_fit(gpui_kit::ObjectFit::Cover)
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .rounded_lg()
                        .overflow_hidden()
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
                                    .large()
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.stop_current_track();
                                        let Some(music) = this.prev.pop() else {
                                            return;
                                        };
                                        let Some(current_music) = this.current_music.take() else {
                                            return;
                                        };
                                        this.next.push_front(current_music);
                                        this.current_music = Some(music);
                                        cx.notify();
                                    }))
                                    .disabled(self.prev.is_empty()),
                            )
                            .child(
                                Button::new("play")
                                    .secondary()
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    .h_full()
                                    .icon(Icon::new(match &self.audio_player.player.is_paused() {
                                        false => IconName::Pause,
                                        true => IconName::Play,
                                    }))
                                    .large()
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        if this.audio_player.player.is_paused()
                                            && this.audio_player.player.empty()
                                        {
                                            this.play_current_track(cx);
                                        } else if this.audio_player.player.is_paused() {
                                            this.resume_current_track();
                                        } else {
                                            this.pause_current_track();
                                        }
                                    }))
                                    .disabled(self.current_music.is_none()),
                            )
                            .child(
                                Button::new("forward")
                                    .secondary()
                                    .flex()
                                    .flex_1()
                                    .min_h_0()
                                    .h_full()
                                    .icon(Icon::new(IconName::ChevronRight))
                                    .large()
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.stop_current_track();
                                        let Some(music) = this.next.pop_front() else {
                                            return;
                                        };
                                        let Some(current_music) = this.current_music.take() else {
                                            return;
                                        };
                                        this.prev.push(current_music);
                                        this.current_music = Some(music);
                                        cx.notify();
                                    }))
                                    .disabled(self.next.is_empty()),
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

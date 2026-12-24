use std::{
    collections::VecDeque, env, fs::File, io::BufReader, path::PathBuf, sync::Arc, time::Duration,
};

use gpui_kit::{
    Entity, Image, Window, WindowControlArea,
    base::{
        Disableable,
        slider::{SliderEvent, SliderState},
    },
    component::{
        ActiveTheme, Icon, IconName, Sizable,
        button::{Button, ButtonVariants},
        slider::Slider,
    },
    div, img,
    prelude::*,
    px,
};
use rfd::AsyncFileDialog;
use rodio::{MixerDeviceSink, Source};
use tracing::{debug, error};

use crate::{
    entities::track::Track,
    services::{audio_player::AudioPlayer, track_loader::TrackLoader},
};

pub struct AppView {
    searching: bool,
    current_music: Option<Track>,
    next: VecDeque<Track>,
    prev: Vec<Track>,
    _handler: MixerDeviceSink,
    audio_player: Arc<AudioPlayer>,
    seek_bar_state: Entity<SliderState>,
}
impl AppView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let handler = rodio::DeviceSinkBuilder::open_default_sink().unwrap();
        let audio_player = AudioPlayer::new(&handler);
        audio_player.player.pause();
        let seek_bar_state = cx.new(|_cx| {
            SliderState::new()
                .min(0.0)
                .max(0.0)
                .step(1.0)
                .default_value(0.0)
        });
        cx.subscribe(&seek_bar_state, |this, _, event: &SliderEvent, cx| {
            if let SliderEvent::Change(value) = event {
                if let Err(err) = this
                    .audio_player
                    .player
                    .try_seek(Duration::from_secs(value.start() as u64))
                {
                    error!("A error has ocurred while trying to seek a position: {err}");
                }
                cx.notify();
            }
        })
        .detach();
        cx.spawn(async |this, cx| {
            loop {
                let seek_bar_timer = cx.background_executor().timer(Duration::from_millis(1000));
                if let Err(err) = this.update_in(cx, |this, window, cx| {
                    if !this.audio_player.player.is_paused() {
                        this.refresh_seek_bar(cx, window);
                        cx.notify()
                    };
                }) {
                    error!("Error updating seek bar: {err}");
                };
                seek_bar_timer.await;
            }
        })
        .detach();
        Self {
            searching: false,
            current_music: None,
            next: VecDeque::new(),
            prev: Vec::new(),
            audio_player: Arc::new(audio_player),
            _handler: handler,
            seek_bar_state,
        }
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
                let tracks = TrackLoader::find_tracks(dir);

                if let Err(err) = this.update(cx, |this, cx| {
                    this.next = tracks.into();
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
        let Ok(file) = File::open(&track_path) else {
            return;
        };
        let buffer = BufReader::new(file);
        let Ok(source) = rodio::Decoder::try_from(buffer) else {
            return;
        };
        let total_duration = source.total_duration();
        music.total_duration = total_duration;
        let audio_player = Arc::clone(&self.audio_player);
        let play_task = cx.background_spawn(async move {
            audio_player.play_track(track_path);
        });
        cx.spawn(async |this, cx| {
            if let Err(err) = this.update_in(cx, |this, window, cx| {
                this.fetch_values_seek_bar(cx, window);
                cx.notify();
            }) {
                error!("Error setting up the seek bar: {err}");
            };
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
    fn stop_current_track(&mut self) {
        if let Some(ref mut music) = self.current_music {
            music.total_duration = None;
        }
        self.audio_player.stop();
    }
    fn clear_tracks(&mut self) {
        self.audio_player.player.stop();
        self.current_music = None;
        self.next.clear();
        self.prev.clear();
    }

    fn refresh_seek_bar(&self, cx: &mut Context<Self>, window: &mut Window) {
        let current_pos = self.audio_player.player.get_pos().as_secs_f32();
        self.seek_bar_state.update(cx, |state, cx| {
            state.set_value(current_pos, window, cx);
        });
    }
    fn fetch_values_seek_bar(&self, cx: &mut Context<Self>, window: &mut Window) {
        self.seek_bar_state.update(cx, |state, cx| {
            let Some(ref music) = self.current_music else {
                return;
            };
            state.set_value(0.0, window, cx);
            if let Some(total_duration) = music.total_duration {
                state.set_max(total_duration.as_secs_f32(), window, cx);
            } else {
                state.set_max(0.0, window, cx);
            }
        });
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
            .child(
                div()
                    .id("title-bar")
                    .flex()
                    .flex_row()
                    .w_full()
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(gpui_kit::MouseButton::Left, |_event, window, _cx| {
                        window.start_window_move();
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .p_2()
                            .w_full()
                            .justify_between()
                            .child("MiMu Player")
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .child(
                                        Button::new("minimize")
                                            .compact()
                                            .ghost()
                                            .window_control_area(WindowControlArea::Min)
                                            .on_click(|_, window, _| {
                                                window.minimize_window();
                                            })
                                            .icon(Icon::new(IconName::Minus)),
                                    )
                                    .child(
                                        Button::new("close")
                                            .compact()
                                            .ghost()
                                            .window_control_area(WindowControlArea::Close)
                                            .on_click(|_, window, _| {
                                                window.remove_window();
                                            })
                                            .icon(Icon::new(IconName::Close)),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .id("body")
                    .p_4()
                    .flex()
                    .flex_col()
                    .max_w(px(300.))
                    .max_h(px(500.))
                    .min_h_0()
                    .flex_1()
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
                                .size_full()
                                .object_fit(gpui_kit::ObjectFit::Cover)
                                .flex()
                                .flex_1()
                                .min_h_0()
                                .rounded_lg()
                                .overflow_hidden()
                                .bg(cx.theme().secondary),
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
                            .gap_2()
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
                                            .compact()
                                            .primary()
                                            .flex()
                                            .flex_1()
                                            .min_h_0()
                                            .h_full()
                                            .icon(Icon::new(IconName::ChevronLeft))
                                            .large()
                                            .on_click(cx.listener(|this, _event, window, cx| {
                                                this.stop_current_track();
                                                this.fetch_values_seek_bar(cx, window);
                                                let Some(music) = this.prev.pop() else {
                                                    return;
                                                };
                                                let Some(current_music) = this.current_music.take()
                                                else {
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
                                            .compact()
                                            .primary()
                                            .flex()
                                            .flex_1()
                                            .min_h_0()
                                            .h_full()
                                            .icon(Icon::new(
                                                match &self.audio_player.player.is_paused() {
                                                    false => IconName::Pause,
                                                    true => IconName::Play,
                                                },
                                            ))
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
                                            .compact()
                                            .primary()
                                            .flex()
                                            .flex_1()
                                            .min_h_0()
                                            .h_full()
                                            .icon(Icon::new(IconName::ChevronRight))
                                            .large()
                                            .on_click(cx.listener(|this, _event, window, cx| {
                                                this.stop_current_track();
                                                this.fetch_values_seek_bar(cx, window);
                                                let Some(music) = this.next.pop_front() else {
                                                    return;
                                                };
                                                let Some(current_music) = this.current_music.take()
                                                else {
                                                    return;
                                                };
                                                this.prev.push(current_music);
                                                this.current_music = Some(music);
                                                cx.notify();
                                            }))
                                            .disabled(self.next.is_empty()),
                                    ),
                            )
                            .child(
                                div()
                                    .id("seek-controls")
                                    .flex()
                                    .flex_col()
                                    .w_full()
                                    .h_8()
                                    .gap_2()
                                    .child(Slider::new(&self.seek_bar_state))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .justify_between()
                                            .child({
                                                let total_minutes =
                                                    self.seek_bar_state.read(cx).value().end();
                                                let minutes = (total_minutes / 60.0).trunc();
                                                let seconds = total_minutes % 60.0;
                                                format!("{:02}:{:02.0}", minutes, seconds)
                                            })
                                            .child(if let Some(ref music) = self.current_music {
                                                if let Some(total_duration) = music.total_duration {
                                                    let total_minutes =
                                                        total_duration.as_secs_f64();
                                                    let minutes = (total_minutes / 60.0).trunc();
                                                    let seconds = total_minutes % 60.0;
                                                    format!("{:02}:{:02.0}", minutes, seconds)
                                                } else {
                                                    "-:-".to_string()
                                                }
                                            } else {
                                                "-:-".to_string()
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div().id("footer").flex().flex_row().child(
                            Button::new("dir-picker")
                                .compact()
                                .ghost()
                                .icon(Icon::new(IconName::Folder))
                                .on_click(cx.listener(|this, _event, _window, cx| {
                                    this.select_dir(cx);
                                }))
                                .disabled(self.searching),
                        ),
                    ),
            )
    }
}

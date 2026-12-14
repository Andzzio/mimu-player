use gpui_kit::{
    base::Disableable,
    component::{
        Icon, IconName, Sizable,
        button::{Button, ButtonVariants},
    },
    div,
    prelude::*,
    px, rgb,
};
use rfd::FileDialog;
use tracing::{debug, error};
#[derive(Default)]
pub struct AppView {
    searching: bool,
}
impl AppView {
    fn inspect_dir(&mut self, cx: &mut Context<Self>) {
        self.searching = true;
        cx.notify();
        let files = cx.background_spawn(async {
            FileDialog::new()
                .add_filter("text", &["txt", "rs"])
                .add_filter("rust", &["rs", "toml"])
                .set_directory("/home/")
                .pick_file()
        });
        cx.spawn(async move |this, cx| {
            let file = files.await;
            if let Err(err) = this.update_in(cx, |this, _window, cx| {
                this.searching = false;
                cx.notify();
            }) {
                error!("Error updating 'searching' while file picking: {err}");
            };
            debug!("{:#?}", file);
        })
        .detach();
    }
}
impl Render for AppView {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        debug!("searching: {}", self.searching);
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
                    .child(
                        div()
                            .id("music-title")
                            .flex()
                            .flex_row()
                            .child("TITULO DE LA MUSICA"),
                    ),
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
                            this.inspect_dir(cx);
                        }))
                        .disabled(self.searching),
                ),
            )
    }
}

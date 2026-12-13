use gpui_kit::{AppContext, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_kit::{div, prelude::*};
use tracing::info;
use tracing_subscriber::EnvFilter;
struct AppView;
impl Render for AppView {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
    }
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    info!("Starting mimu-player");
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("dev: Mimu Player".into()),
                        ..Default::default()
                    }),
                    window_bounds: Some(WindowBounds::centered(None, size(px(600.), px(800.)), cx)),
                    app_id: Some("mimu-player".into()),
                    ..Default::default()
                },
                cx,
                |_window, cx| cx.new(|_cx| AppView {}),
            )
            .detach_and_log_err(cx);
        });
    Ok(())
}

use gpui_kit::component::{Theme, ThemeRegistry};
use gpui_kit::{App, SharedString};
use gpui_kit::{AppContext, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use mimu_player::views::app::AppView;
use std::path::PathBuf;
use tracing::info;
use tracing_subscriber::EnvFilter;

pub fn init_theme(cx: &mut App) {
    let theme_name = SharedString::from("Ayu Dark");
    if let Err(err) = ThemeRegistry::watch_dir(PathBuf::from("./src/themes/"), cx, move |cx| {
        if let Some(theme) = ThemeRegistry::global(cx).themes().get(&theme_name).cloned() {
            Theme::update(cx, |current| current.apply_config(&theme));
        }
    }) {
        tracing::error!("Failed to watch themes directory: {}", err);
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
            gpui_kit::component::init(cx);
            init_theme(cx);
            gpui_kit::open_window(
                WindowOptions {
                    app_owns_titlebar_drag: true,
                    titlebar: Some(TitlebarOptions {
                        title: Some("dev: Mimu Player".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    window_bounds: Some(WindowBounds::centered(None, size(px(300.), px(500.)), cx)),
                    window_min_size: Some(size(px(300.), px(500.))),
                    is_resizable: false,
                    app_id: Some("mimu-player".into()),
                    ..Default::default()
                },
                cx,
                |_window, cx| cx.new(AppView::new),
            )
            .detach_and_log_err(cx);
        });
    Ok(())
}

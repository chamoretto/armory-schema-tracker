use gpui_kit::*;
use marathon_schema_tracker::app::{AppView, Cli};
use marathon_schema_tracker::model::Category;
use marathon_schema_tracker::ui::{configure_theme, load_fonts};

fn parse_cli() -> Cli {
    let mut cli = Cli {
        category: None,
        select: None,
        query: String::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--category" => {
                if let Some(value) = args.next() {
                    cli.category = Category::from_slug(&value);
                }
            }
            "--select" => cli.select = args.next(),
            "--search" => cli.query = args.next().unwrap_or_default(),
            _ => {}
        }
    }
    cli
}

fn main() {
    let cli = parse_cli();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            load_fonts(cx);
            configure_theme(cx);

            let window_size = size(px(1440.), px(900.));
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, window_size, cx)),
                window_min_size: Some(size(px(1180.), px(700.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("The Armory - Marathon Schema Tracker".into()),
                    ..Default::default()
                }),
                app_id: Some("marathon-schema-tracker".into()),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| AppView::new(window, cx, cli))
            })
            .detach_and_log_err(cx);
        });
}

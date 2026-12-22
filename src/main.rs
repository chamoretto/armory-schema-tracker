use armory_schema_tracker::app::{AppView, Cli};
use armory_schema_tracker::i18n::Locale;
use armory_schema_tracker::model::Category;
use armory_schema_tracker::ui::{configure_theme, load_fonts};
use armory_schema_tracker::update::{self, RepoRef};
use gpui_kit::*;

fn parse_update_cli(args: &[String]) -> i32 {
    let mut check = false;
    let mut force = false;
    let mut repo = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--check" => check = true,
            "--force" => force = true,
            "--repo-url" => {
                i += 1;
                let Some(value) = args.get(i) else {
                    eprintln!("--repo-url requires a value");
                    return 2;
                };
                match value.parse::<RepoRef>() {
                    Ok(parsed) => repo = Some(parsed),
                    Err(reason) => {
                        eprintln!("{reason}");
                        return 2;
                    },
                }
            },
            "--help" | "-h" => {
                println!(
                    "Usage: armory-schema-tracker update [--check] [--force] [--repo-url <URL>]\n\n\
                     Checks the GitHub releases of the default repository (or --repo-url) and\n\
                     installs the newest stable Windows desktop exe in place.\n\n\
                     Exit codes: 0 = up to date or installed, 1 = update available with --check, 2 = trouble"
                );
                return 0;
            },
            other => {
                eprintln!("unknown update argument: {other}");
                return 2;
            },
        }
        i += 1;
    }
    let repo = repo.unwrap_or_else(RepoRef::default_repo);
    update::run_cli(check, force, &repo)
}

fn parse_cli(args: Vec<String>) -> Cli {
    let mut cli = Cli {
        category: None,
        select: None,
        query: String::new(),
        update_repo: None,
        no_update: update::env_no_update(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--category" => {
                if let Some(value) = args.next() {
                    cli.category = Category::from_slug(&value);
                }
            },
            "--select" => cli.select = args.next(),
            "--search" => cli.query = args.next().unwrap_or_default(),
            "--no-update" => cli.no_update = true,
            "--repo-url" => {
                if let Some(value) = args.next() {
                    match value.parse::<RepoRef>() {
                        Ok(repo) => cli.update_repo = Some(repo),
                        Err(reason) => {
                            eprintln!("{reason}");
                            std::process::exit(2);
                        },
                    }
                }
            },
            _ => {},
        }
    }
    cli
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("update") {
        std::process::exit(parse_update_cli(&args[1..]));
    }
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("armory-schema-tracker {}", update::current_version());
        return;
    }
    let cli = parse_cli(args);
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
                    title: Some(Locale::En.t("window-title").into()),
                    ..Default::default()
                }),
                app_id: Some("armory-schema-tracker".into()),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| AppView::new(window, cx, cli)))
                .detach_and_log_err(cx);
        });
}

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;

use gpui_kit::{AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use nota_app::session::SessionOptions;
use nota_gui::{Icons, Shell, open_session};

/// What the command line asks for.
enum Launch {
    Version,
    Open { data_directory: Option<PathBuf> },
}

fn launch() -> Result<Launch, String> {
    let mut args = std::env::args_os().skip(1);
    let mut data_directory = None;
    while let Some(arg) = args.next() {
        if arg == "--version" {
            return Ok(Launch::Version);
        } else if arg == "--data-dir" {
            let path = args.next().ok_or("--data-dir needs a path")?;
            data_directory = Some(PathBuf::from(path));
        } else {
            return Err(format!("unknown argument {}", arg.to_string_lossy()));
        }
    }
    Ok(Launch::Open { data_directory })
}

fn main() -> ExitCode {
    let opened = launch().and_then(|launch| match launch {
        Launch::Version => {
            println!("nota {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        Launch::Open { data_directory } => {
            open_session(SessionOptions { data_directory }).map_err(|error| error.message)
        }
    });
    let (session, saved) = match opened {
        Ok(opened) => opened,
        Err(message) => {
            eprintln!("nota: {message}");
            return ExitCode::FAILURE;
        }
    };
    gpui_kit::application().with_assets(Icons).run(move |cx| {
        // Nota installs no HTTP client. Preview therefore cannot fetch a remote image.
        nota_gui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1180.), px(800.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Nota".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let opened = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Shell::new(session, saved, window, cx))
        });
        if opened.is_err() {
            cx.quit();
        }
    });
    ExitCode::SUCCESS
}

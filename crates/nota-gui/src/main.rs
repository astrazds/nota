#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use nota_app::session::SessionOptions;
use nota_gui::{Icons, open_session};

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Launch {
    Version,
    Open { data_directory: Option<PathBuf> },
}

fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Launch, String> {
    let mut args = args.into_iter();
    let mut data_directory = None;
    while let Some(arg) = args.next() {
        if arg == "--version" {
            return Ok(Launch::Version);
        } else if arg == "--data-dir" {
            let path = args
                .next()
                .filter(|path| !path.is_empty())
                .ok_or("Give --data-dir the folder that holds the notebook.")?;
            let path = std::path::absolute(&path).map_err(|error| {
                format!(
                    "Nota could not find the folder {}. {error}",
                    path.to_string_lossy()
                )
            })?;
            data_directory = Some(path);
        } else {
            return Err(format!(
                "Nota does not recognise the argument {}.",
                arg.to_string_lossy()
            ));
        }
    }
    Ok(Launch::Open { data_directory })
}

fn main() -> ExitCode {
    let opened = parse(std::env::args_os().skip(1)).and_then(|launch| match launch {
        Launch::Version => {
            // `xtask package` reads this line from a pipe, which a build with no console still has.
            println!("nota {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        Launch::Open { data_directory } => {
            open_session(SessionOptions { data_directory }).map_err(|error| error.message)
        }
    });
    gpui_kit::application().with_assets(Icons).run(move |cx| {
        if nota_gui::open(opened, cx) {
            return;
        }
        // On macOS GPUI quits through `[NSApp terminate:]`, which ends the process with
        // code 0 and never returns from `run`, so a launch error exits here instead.
        if cx.windows().is_empty() {
            std::process::exit(1);
        }
        cx.on_window_closed(|_, _| std::process::exit(1)).detach();
    });
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Launch, String> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn a_relative_data_directory_resolves_against_the_working_directory() {
        let expected = std::env::current_dir().unwrap().join("profile");
        assert_eq!(
            parsed(&["--data-dir", "profile"]),
            Ok(Launch::Open {
                data_directory: Some(expected)
            })
        );
    }

    #[test]
    fn version_wins_and_no_arguments_open_the_default_profile() {
        assert_eq!(parsed(&["--version"]), Ok(Launch::Version));
        assert_eq!(
            parsed(&[]),
            Ok(Launch::Open {
                data_directory: None
            })
        );
    }

    #[test]
    fn a_bad_command_line_says_what_is_wrong() {
        assert_eq!(
            parsed(&["--data-dir"]),
            Err("Give --data-dir the folder that holds the notebook.".to_string())
        );
        assert_eq!(
            parsed(&["--colour"]),
            Err("Nota does not recognise the argument --colour.".to_string())
        );
    }
}

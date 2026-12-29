use log::LevelFilter;
use std::process::ExitCode;
use win_move::common::config::get_config_hotkeys;
use win_move::common::logic::main_loop;
use win_move::common::traits::HotkeyHandler;
use win_move::windows::desktop::WindowsDesktop;
use win_move::windows::hotkey_handler::WindowsHotKeyHandler;

const USAGE: &str = "Usage: win-move [--log-level <off|error|warn|info|debug|trace>]";

fn log_builder(args: &[String]) -> Result<env_logger::Builder, String> {
    let value = match args {
        [] => return Ok(env_logger::Builder::from_default_env()),
        [flag, value] if flag == "--log-level" => value.as_str(),
        [arg] if arg == "--log-level" => return Err("Missing log level".into()),
        [arg] => arg
            .strip_prefix("--log-level=")
            .ok_or("Unexpected argument")?,
        _ => return Err("Unexpected arguments".into()),
    };
    let level = value
        .parse::<LevelFilter>()
        .map_err(|_| format!("Invalid log level: {value}"))?;

    // An explicit level replaces even module-specific RUST_LOG directives.
    let mut builder = env_logger::Builder::new();
    builder.filter_level(level);
    if let Ok(style) = std::env::var("RUST_LOG_STYLE") {
        builder.parse_write_style(&style);
    }
    Ok(builder)
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [arg] if arg == "--help" || arg == "-h") {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    match log_builder(&args) {
        Ok(mut builder) => builder.init(),
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            return Ok(ExitCode::from(2));
        }
    }

    let keys = get_config_hotkeys();

    let hotkey_handler = WindowsHotKeyHandler::new();
    let system = WindowsDesktop::new();

    hotkey_handler.register_hotkeys(keys)?;
    main_loop(&hotkey_handler, &system);
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_preserves_environment_filter() {
        assert_eq!(
            log_builder(&[]).unwrap().build().filter(),
            env_logger::Builder::from_default_env().build().filter()
        );
    }

    #[test]
    fn cli_selects_log_level() {
        for level in LevelFilter::iter() {
            let args = ["--log-level".into(), level.to_string()];
            assert_eq!(log_builder(&args).unwrap().build().filter(), level);
        }
        let args = ["--log-level=debug".into()];
        assert_eq!(
            log_builder(&args).unwrap().build().filter(),
            LevelFilter::Debug
        );
    }

    #[test]
    fn invalid_arguments_are_rejected() {
        for args in [
            vec!["--log-level"],
            vec!["--log-level="],
            vec!["--log-level", "verbose"],
            vec!["--log-level", "info", "extra"],
            vec!["--unknown"],
        ] {
            let args: Vec<_> = args.into_iter().map(String::from).collect();
            assert!(log_builder(&args).is_err());
        }
    }
}

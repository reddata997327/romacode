//! Worker panics go to the log, leaving the renderer in control of the screen. An uncaught UI-thread panic restores
//! the terminal and exits with 101. A panic caught by the plugin host must leave both the app and its terminal
//! running.

use std::backtrace::Backtrace;

/// Installs the hook. Call it on the UI thread before the TUI's `App` is created.
pub fn install() {
    let ui = std::thread::current().id();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let backtrace = Backtrace::force_capture().to_string();
        log::error!(
            thread = thread.name().unwrap_or("<unnamed>"),
            backtrace = backtrace.as_str();
            "panic {info}"
        );
        if thread.id() != ui || romacode_plugin::contain::catching() {
            return;
        }
        match crate::telemetry::file() {
            Some(path) => eprintln!("romacode-native {info}\nThe backtrace is in {}", path.display()),
            None => eprintln!("romacode-native {info}\n{backtrace}"),
        }
        crate::telemetry::flush();
        std::process::exit(101);
    }));
}


// port of: Arc-160.8/arc-core/src/arc/util/Log.java

//! Logging with `@` placeholders and `&xx` terminal color codes.
//!
//! The Java statics (`useColors`, `level`, `logger`, `formatter`) are shared between threads in
//! Java (worker threads log too), so they live behind a `RwLock`; the handler is called without
//! holding the lock. Arguments are `&dyn Display` (`Object...` in Java, printed with `String.valueOf`).

use std::fmt::Display;
use std::sync::{Arc, LazyLock, RwLock};

use crate::rt::throwable::Throwable;
use crate::util::color_codes::ColorCodes;
use crate::util::strings::Strings;

crate::java_enum! {
    pub enum LogLevel {
        debug,
        info,
        warn,
        err,
        none,
    }
}

pub trait LogFormatter: Send + Sync {
    fn format(&self, text: &str, use_colors: bool, args: &[&dyn Display]) -> String;
}

pub trait LogHandler: Send + Sync {
    fn log(&self, level: LogLevel, text: &str);
}

/// Lambdas `(level, text) -> {...}` are log handlers.
impl<F: Fn(LogLevel, &str) + Send + Sync> LogHandler for F {
    fn log(&self, level: LogLevel, text: &str) {
        self(level, text)
    }
}

pub struct DefaultLogFormatter;

impl LogFormatter for DefaultLogFormatter {
    fn format(&self, text: &str, use_colors: bool, args: &[&dyn Display]) -> String {
        let text = Strings::format(text, args);
        if use_colors {
            Log::add_colors(&text)
        } else {
            Log::remove_colors(&text)
        }
    }
}

pub struct DefaultLogHandler;

impl LogHandler for DefaultLogHandler {
    fn log(&self, level: LogLevel, text: &str) {
        let prefix = match level {
            LogLevel::debug => "&lc&fb",
            LogLevel::info => "&fb",
            LogLevel::warn => "&ly&fb",
            LogLevel::err => "&lr&fb",
            LogLevel::none => "",
        };
        println!("{}", Log::format(&format!("{prefix}{text}&fr"), &[]));
    }
}

pub struct NoopLogHandler;

impl LogHandler for NoopLogHandler {
    fn log(&self, _level: LogLevel, _text: &str) {}
}

struct LogState {
    use_colors: bool,
    level: LogLevel,
    logger: Arc<dyn LogHandler>,
    formatter: Arc<dyn LogFormatter>,
}

static STATE: LazyLock<RwLock<LogState>> = LazyLock::new(|| {
    RwLock::new(LogState {
        use_colors: true,
        level: LogLevel::info,
        logger: Arc::new(DefaultLogHandler),
        formatter: Arc::new(DefaultLogFormatter),
    })
});

pub struct Log;

impl Log {
    /// `Log.useColors`
    pub fn use_colors() -> bool {
        STATE.read().unwrap().use_colors
    }

    pub fn set_use_colors(v: bool) {
        STATE.write().unwrap().use_colors = v;
    }

    /// `Log.level`
    pub fn level() -> LogLevel {
        STATE.read().unwrap().level
    }

    pub fn set_level(level: LogLevel) {
        STATE.write().unwrap().level = level;
    }

    /// `Log.logger`
    pub fn logger() -> Arc<dyn LogHandler> {
        STATE.read().unwrap().logger.clone()
    }

    pub fn set_logger(logger: impl LogHandler + 'static) {
        STATE.write().unwrap().logger = Arc::new(logger);
    }

    /// `Log.formatter`
    pub fn formatter() -> Arc<dyn LogFormatter> {
        STATE.read().unwrap().formatter.clone()
    }

    pub fn set_formatter(formatter: impl LogFormatter + 'static) {
        STATE.write().unwrap().formatter = Arc::new(formatter);
    }

    pub fn log(level: LogLevel, text: &str, args: &[&dyn Display]) {
        if Self::level().ordinal() > level.ordinal() {
            return;
        }
        let formatted = Self::format(text, args);
        Self::logger().log(level, &formatted);
    }

    pub fn debug(text: &str, args: &[&dyn Display]) {
        Self::log(LogLevel::debug, text, args);
    }

    /// `debug(Object object)`
    pub fn debug_obj(object: &dyn Display) {
        Self::debug(&object.to_string(), &[]);
    }

    pub fn info_list(args: &[&dyn Display]) {
        if Self::level().ordinal() > LogLevel::info.ordinal() {
            return;
        }
        let mut build = String::new();
        for o in args {
            build.push_str(&o.to_string());
            build.push(' ');
        }
        Self::info(&build, &[]);
    }

    pub fn info_tag(tag: &str, text: &str) {
        Self::log(LogLevel::info, &format!("[{tag}] {text}"), &[]);
    }

    pub fn info(text: &str, args: &[&dyn Display]) {
        Self::log(LogLevel::info, text, args);
    }

    /// `info(Object object)`
    pub fn info_obj(object: &dyn Display) {
        Self::info(&object.to_string(), &[]);
    }

    pub fn warn(text: &str, args: &[&dyn Display]) {
        Self::log(LogLevel::warn, text, args);
    }

    pub fn err_tag(tag: &str, text: &str) {
        Self::log(LogLevel::err, &format!("[{tag}] {text}"), &[]);
    }

    pub fn err(text: &str, args: &[&dyn Display]) {
        Self::log(LogLevel::err, text, args);
    }

    /// `err(Throwable th)`: logs the stack trace.
    pub fn err_throwable(th: &Throwable) {
        Self::err(&th.stack_trace_string(), &[]);
    }

    /// `err(String text, Throwable th)`
    pub fn err_with(text: &str, th: &Throwable) {
        Self::err(&format!("{text}: {}", th.stack_trace_string()), &[]);
    }

    pub fn format(text: &str, args: &[&dyn Display]) -> String {
        Self::format_colors(text, Self::use_colors(), args)
    }

    pub fn format_colors(text: &str, use_colors: bool, args: &[&dyn Display]) -> String {
        Self::formatter().format(text, use_colors, args)
    }

    pub fn remove_colors(text: &str) -> String {
        let mut text = text.to_string();
        for color in &ColorCodes::get().codes {
            text = text.replace(&format!("&{color}"), "");
        }
        text
    }

    pub fn add_colors(text: &str) -> String {
        let cc = ColorCodes::get();
        let mut text = text.to_string();
        for i in 0..cc.codes.len() {
            text = text.replace(&format!("&{}", cc.codes[i]), cc.values[i]);
        }
        text
    }
}

// port of: Arc-160.8/arc-core/src/arc/util/ColorCodes.java

//! Note that these color codes will only work on linux or mac terminals.
//!
//! The Java fields are mutable statics only written by the static initializer; here they are an
//! immutable `ColorCodes` initialized on first use (`ColorCodes::get()`).

use std::sync::LazyLock;

use crate::util::os::OS;

pub struct ColorCodes {
    pub flush: &'static str,
    pub reset: &'static str,
    pub bold: &'static str,
    pub italic: &'static str,
    pub underline: &'static str,
    pub black: &'static str,
    pub red: &'static str,
    pub green: &'static str,
    pub yellow: &'static str,
    pub blue: &'static str,
    pub purple: &'static str,
    pub cyan: &'static str,
    pub light_black: &'static str,
    pub light_red: &'static str,
    pub light_green: &'static str,
    pub light_yellow: &'static str,
    pub light_blue: &'static str,
    pub light_magenta: &'static str,
    pub light_cyan: &'static str,
    pub light_white: &'static str,
    pub white: &'static str,
    pub back_default: &'static str,
    pub back_red: &'static str,
    pub back_green: &'static str,
    pub back_yellow: &'static str,
    pub back_blue: &'static str,
    /// Color code names (without `&`), in declaration order.
    pub codes: Vec<&'static str>,
    /// The escape sequences matching `codes`.
    pub values: Vec<&'static str>,
}

static INSTANCE: LazyLock<ColorCodes> = LazyLock::new(ColorCodes::init);

impl ColorCodes {
    pub fn get() -> &'static ColorCodes {
        &INSTANCE
    }

    fn init() -> ColorCodes {
        let os = OS::get();
        //disable color codes on windows/android (ignore windows terminal which supports colors)
        let disabled = (os.is_windows && !OS::has_env("WT_SESSION")) || os.is_android;
        let c = |s: &'static str| if disabled { "" } else { s };
        let mut cc = ColorCodes {
            flush: c("\x1b[H\x1b[2J"),
            reset: c("\x1b[0m"),
            bold: c("\x1b[1m"),
            italic: c("\x1b[3m"),
            underline: c("\x1b[4m"),
            black: c("\x1b[30m"),
            red: c("\x1b[31m"),
            green: c("\x1b[32m"),
            yellow: c("\x1b[33m"),
            blue: c("\x1b[34m"),
            purple: c("\x1b[35m"),
            cyan: c("\x1b[36m"),
            light_black: c("\x1b[90m"),
            light_red: c("\x1b[91m"),
            light_green: c("\x1b[92m"),
            light_yellow: c("\x1b[93m"),
            light_blue: c("\x1b[94m"),
            light_magenta: c("\x1b[95m"),
            light_cyan: c("\x1b[96m"),
            light_white: c("\x1b[97m"),
            white: c("\x1b[37m"),
            back_default: c("\x1b[49m"),
            back_red: c("\x1b[41m"),
            back_green: c("\x1b[42m"),
            back_yellow: c("\x1b[43m"),
            back_blue: c("\x1b[44m"),
            codes: Vec::new(),
            values: Vec::new(),
        };
        let map: [(&'static str, &'static str); 26] = [
            ("bd", cc.back_default),
            ("br", cc.back_red),
            ("bg", cc.back_green),
            ("by", cc.back_yellow),
            ("bb", cc.back_blue),
            ("ff", cc.flush),
            ("fr", cc.reset),
            ("fb", cc.bold),
            ("fi", cc.italic),
            ("fu", cc.underline),
            ("k", cc.black),
            ("lk", cc.light_black),
            ("lw", cc.light_white),
            ("r", cc.red),
            ("g", cc.green),
            ("y", cc.yellow),
            ("b", cc.blue),
            ("p", cc.purple),
            ("c", cc.cyan),
            ("lr", cc.light_red),
            ("lg", cc.light_green),
            ("ly", cc.light_yellow),
            ("lm", cc.light_magenta),
            ("lb", cc.light_blue),
            ("lc", cc.light_cyan),
            ("w", cc.white),
        ];
        cc.codes = map.iter().map(|e| e.0).collect();
        cc.values = map.iter().map(|e| e.1).collect();
        cc
    }
}

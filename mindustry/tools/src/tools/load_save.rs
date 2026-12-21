// no Java equivalent: a diagnostic for save files

//! `mindustry-tools load-save <file>...`: loads each save with the headless game (the same `SaveIO.load` the client uses), then writes it to
//! memory and reads it back, and reports the failures.

use arc_core::files::fi::Fi;
use mindustry::io::save_io::SaveIO;

use crate::tools::headless_setup;

/// `load-save`
pub fn main(args: &[String]) {
    headless_setup::setup();
    let mut failed = 0;
    for path in args {
        let file = Fi::new(path);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| SaveIO::load(&file).map_err(|e| e.0.to_string())));
        match r {
            Ok(Ok(())) => {
                let out = Fi::new(&format!("{path}.roundtrip"));
                let w = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| SaveIO::save(&out)));
                let ok = w.is_ok() && SaveIO::load(&out).is_ok();
                if std::env::var_os("KEEP").is_none() {
                    out.delete();
                }
                println!("{path}: loaded{}", if ok { ", round trip ok" } else { ", ROUND TRIP FAILED" });
                if !ok {
                    failed += 1;
                }
            }
            Ok(Err(e)) => {
                println!("{path}: FAILED: {e}");
                failed += 1;
            }
            Err(_) => {
                println!("{path}: PANIC");
                failed += 1;
            }
        }
    }
    std::process::exit(if failed > 0 { 1 } else { 0 });
}

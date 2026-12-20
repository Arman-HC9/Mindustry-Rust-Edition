// port of: Mindustry-160.8/core/src/mindustry/net/BeControl.java

// Deviation: the Java code finds its own jar through `getProtectionDomain().getCodeSource()`; here that is `std::env::current_exe()`.
// Bleeding-edge builds are only published as jars, so the restart command is the Java one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::Arc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::rt::main_post::remote;
use arc_core::util::http::Http;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::serialization::jval::Jval;
use arc_core::util::strings::Strings;

use crate::core::version::Version;
use crate::gen_::Icon;
use crate::graphics::pal::Pal;
use crate::net::administration::Config;
use crate::ui::bar::Bar;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::vars::Vars;

/// Handles control of bleeding edge builds.
pub struct BeControl {
    check_updates: Cell<bool>,
    update_available: Cell<bool>,
    update_url: RefCell<String>,
    update_build: Cell<i32>,
}

/// What the HTTP thread found.
enum Found {
    Update { build: i32, url: String },
    None,
}

impl BeControl {
    const UPDATE_INTERVAL: f32 = 60.0;

    /// `new BeControl()`
    pub fn new() -> BeControl {
        BeControl { check_updates: Cell::new(true), update_available: Cell::new(false), update_url: RefCell::new(String::new()), update_build: Cell::new(0) }
    }

    /// @return whether this is a bleeding edge build.
    /// `active()`
    pub fn active(&self) -> bool {
        Version::get().type_ == "bleeding-edge" && !Vars::steam()
    }

    /// `init()`
    pub fn init(self: &Rc<Self>) {
        if self.active() {
            let this = Rc::downgrade(self);
            let tick = remote(move |()| {
                if let Some(t) = this.upgrade() {
                    if (Vars::client_loaded() || Vars::headless()) && t.check_updates.get() && !Vars::mobile() {
                        t.check_update(Rc::new(|_| {}));
                    }
                }
            });
            arc_core::util::timer::Timer::schedule_runnable_interval(move || tick.send(()), Self::UPDATE_INTERVAL, Self::UPDATE_INTERVAL);
        }

        if OS::has_prop("becopy") {
            let result = std::panic::catch_unwind(|| {
                let dest = Fi::get(&OS::prop("becopy").unwrap_or_default());
                let self_path = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                let selff = Fi::get(&self_path);

                for file in selff.parent().find_all_by(|f| f.path() != selff.path()) {
                    file.delete();
                }

                selff.copy_to(&dest);
            });
            if result.is_err() {
                Log::err("Failed to copy the new build.", &[]);
            }
        }
    }

    /// asynchronously checks for updates.
    /// `checkUpdate(Boolc done)`
    pub fn check_update(self: &Rc<Self>, done: Rc<dyn Fn(bool)>) {
        let this = Rc::downgrade(self);
        let on_result = remote(move |found: Found| {
            let Some(t) = this.upgrade() else { return };
            match found {
                Found::Update { build, url } => {
                    t.update_available.set(true);
                    t.update_build.set(build);
                    *t.update_url.borrow_mut() = url;
                    t.show_update_dialog();
                    done(true);
                }
                Found::None => done(false),
            }
        });
        let headless = Vars::headless();
        let current_build = Version::get().build;
        let on_err = on_result.clone();
        Http::get("https://api.github.com/repos/Anuken/MindustryBuilds/releases/latest")
            .error(move |_| {
                // don't log the error, as it would clog output if there is no internet. make sure it's handled to prevent infinite loading.
                on_err.send(Found::None);
            })
            .submit(move |mut res| {
                let val = Jval::read(&res.get_result_as_string());
                let new_build = Strings::parse_int(&val.get_string_or("tag_name", "0").unwrap_or_default());
                if new_build > current_build {
                    let prefix = if headless { "Mindustry-BE-Server" } else { "Mindustry-BE-Desktop" };
                    let asset = val.get("assets").and_then(|a| a.as_array().iter().find(|v| v.get_string_or("name", "").unwrap_or_default().starts_with(prefix)).cloned());
                    let url = asset.map(|a| a.get_string_or("browser_download_url", "").unwrap_or_default()).unwrap_or_default();
                    on_result.send(Found::Update { build: new_build, url });
                } else {
                    on_result.send(Found::None);
                }
                Ok(())
            });
    }

    /// @return whether a new update is available
    /// `isUpdateAvailable()`
    pub fn is_update_available(&self) -> bool {
        self.update_available.get()
    }

    /// shows the dialog for updating the game on desktop, or a prompt for doing so on the server
    /// `showUpdateDialog()`
    pub fn show_update_dialog(self: &Rc<Self>) {
        if !self.update_available.get() {
            return;
        }

        let (update_build, update_url) = (self.update_build.get(), self.update_url.borrow().clone());
        if !Vars::headless() {
            self.check_updates.set(false);
            let (t1, t2) = (Rc::downgrade(self), Rc::downgrade(self));
            let url = update_url;
            Vars::ui().show_custom_confirm(
                &format!("{} {}", Core::bundle().format("be.update", &[arc_core::rt::message_format::FmtArg::Str(String::new())]), update_build),
                "@be.update.confirm",
                "@ok",
                "@be.ignore",
                Rc::new(move || {
                    let _ = &t1;
                    Self::download_and_restart(&url, update_build);
                }),
                Rc::new(move || {
                    if let Some(t) = t2.upgrade() {
                        t.check_updates.set(false);
                    }
                }),
            );
        } else {
            Log::info("&lcA new update is available: &lyBleeding Edge build @", &[&update_build]);
            if Config::auto_update().bool() {
                Log::info("&lcAuto-downloading next version...", &[]);

                // download new file from github
                let self_path = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                let source = Fi::get(&self_path);
                let dest = source.sibling(&format!("server-be-{update_build}.jar"));

                let (source2, dest2) = (source.clone(), dest.clone());
                let done = remote(move |()| {
                    Log::info("&lcSaving...", &[]);
                    crate::io::save_io::SaveIO::save(&Vars::save_directory().child(&format!("autosavebe.{}", Vars::saveExtension)));
                    Log::info("&lcAutosaved.", &[]);

                    Vars::net_server().kick_all(crate::net::packets::KickReason::serverRestarting);
                    std::thread::sleep(std::time::Duration::from_millis(500));

                    Log::info("&lcVersion downloaded, exiting. Note that if you are not using a auto-restart script, the server will not restart automatically.", &[]);
                    // replace old file with new
                    dest2.copy_to(&source2);
                    dest2.delete();
                    std::process::exit(2); // this will cause a restart if using the script
                });
                let size_log = remote(|len: i32| Log::info("&ly| Size: @ MB.", &[&Strings::fixed(len as f32 / 1024.0 / 1024.0, 2)]));
                Self::download(&update_url, &dest, move |len| size_log.send(len), |_| {}, || false, move || done.send(()), |e| Log::err("@", &[&e]));
            }
            self.check_updates.set(false);
        }
    }

    /// The desktop branch of `showUpdateDialog`: downloads the new build with a progress dialog, then restarts with it.
    fn download_and_restart(url: &str, update_build: i32) {
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(AtomicU32::new(0f32.to_bits()));
        let length = Arc::new(AtomicI32::new(0));
        let file = Vars::bebuild_directory().child(&format!("client-be-{update_build}.jar"));
        let file_dest = match OS::prop("becopy") {
            Some(p) => Fi::get(&p),
            None => Fi::get(&std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default()),
        };

        let dialog = BaseDialog::new("@be.updating");

        let dw = Rc::downgrade(&dialog);
        let on_done = {
            let (file, file_dest) = (file.clone(), file_dest.clone());
            remote(move |()| {
                let mut args: Vec<String> = Vec::new();
                if OS::get().is_mac {
                    args.push("-XstartOnFirstThread".to_string());
                }
                args.extend([format!("-DlastBuild={}", Version::get().build), "-Dberestart".to_string(), format!("-Dbecopy={}", file_dest.absolute_path()), "-jar".to_string(), file.absolute_path()]);
                match std::process::Command::new(Vars::java_path()).args(&args).spawn() {
                    Ok(_) => std::process::exit(0),
                    Err(e) => Vars::ui().show_exception("", &e.to_string(), ""),
                }
            })
        };
        let on_err = remote(move |msg: String| {
            if let Some(d) = dw.upgrade() {
                d.hide();
            }
            Vars::ui().show_exception("", &msg, "");
        });
        let (len2, prog2, cancel2) = (length.clone(), progress.clone(), cancel.clone());
        Self::download(
            url,
            &file,
            move |i| len2.store(i, Ordering::Relaxed),
            move |v| prog2.store(v.to_bits(), Ordering::Relaxed),
            move || cancel2.load(Ordering::Relaxed),
            move || on_done.send(()),
            move |e| on_err.send(e),
        );

        let (len3, prog3, prog4) = (length, progress.clone(), progress);
        dialog
            .cont
            .add(Bar::new_prov(
                Rc::new(move || {
                    let (l, p) = (len3.load(Ordering::Relaxed), f32::from_bits(prog3.load(Ordering::Relaxed)));
                    if l == 0 { Core::bundle().get("be.updating") } else { format!("{}/{} MB", (p * l as f32) as i32 / 1024 / 1024, l / 1024 / 1024) }
                }),
                Rc::new(|| Pal::accent),
                Rc::new(move || f32::from_bits(prog4.load(Ordering::Relaxed))),
            ))
            .width(400.0)
            .height(70.0);
        let (cancel3, dw) = (cancel, Rc::downgrade(&dialog));
        dialog
            .buttons
            .button_image("@cancel", Icon::cancel(), Rc::new(move || {
                cancel3.store(true, Ordering::Relaxed);
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }))
            .size_wh(210.0, 64.0);
        arc_core::scene::element::ElementExt::set_fill_parent(&*dialog, false);
        dialog.show();
    }

    /// `download(String furl, Fi dest, Intc length, Floatc progressor, Boolp canceled, Runnable done, Cons<Throwable> error)`
    fn download(
        furl: &str,
        dest: &Fi,
        length: impl Fn(i32) + Send + Sync + 'static,
        progressor: impl Fn(f32) + Send + Sync + 'static,
        canceled: impl Fn() -> bool + Send + Sync + 'static,
        done: impl Fn() + Send + Sync + 'static,
        error: impl Fn(String) + Send + Sync + 'static,
    ) {
        use std::io::{Read, Write};
        let dest_path = dest.absolute_path();
        let (length, progressor, canceled, done, error) = (Arc::new(length), Arc::new(progressor), Arc::new(canceled), Arc::new(done), Arc::new(error));
        let error2 = error.clone();
        Http::get(furl)
            .error(move |e| error2(e.to_throwable().message.unwrap_or_default()))
            .submit(move |mut res| {
                let mut run = || -> Result<(), String> {
                    let size: i64 = res.get_content_length();
                    let Some(mut input) = res.get_result_as_stream() else { return Ok(()) };
                    let mut out = std::fs::File::create(&dest_path).map_err(|e| e.to_string())?;

                    let mut data = [0u8; 4096];
                    let mut counter: i64 = 0;
                    length(size as i32);
                    loop {
                        let x = input.read(&mut data).map_err(|e| e.to_string())?;
                        if x == 0 || canceled() {
                            break;
                        }
                        counter += x as i64;
                        progressor(counter as f32 / size as f32);
                        out.write_all(&data[..x]).map_err(|e| e.to_string())?;
                    }
                    drop(out);
                    if !canceled() {
                        done();
                    }
                    Ok(())
                };
                if let Err(e) = run() {
                    error(e);
                }
                Ok(())
            });
    }
}

impl Default for BeControl {
    fn default() -> Self {
        Self::new()
    }
}

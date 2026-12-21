// port of: Mindustry-160.8/core/src/mindustry/net/SteamAdmin.java

//! Handles a database of banned Steam users. (Port note: the ban list is fetched over HTTP and parsed from JSON on the main
//! thread; the statics are thread-local, the game runs on one thread.)

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use arc_core::core::Core;
use arc_core::util::http::{Http, HttpError};
use arc_core::util::log::Log;
use arc_core::util::serialization::jval::Jval;
use arc_core::util::timer::Timer;

use crate::gen_::Groups;
use crate::net::packets::KickReason;
use crate::vars::Vars;

const CHECK_INTERVAL: f32 = 60.0 * 5.0;

#[derive(Default)]
struct SteamAdminData {
    bans: HashSet<String>,
    admins: HashSet<String>,
}

thread_local! {
    static SCHEDULED: Cell<bool> = const { Cell::new(false) };
    static DATA: RefCell<SteamAdminData> = RefCell::new(SteamAdminData::default());
}

/// `SteamAdmin.fetch()`
pub fn fetch() {
    fetch_cache_bust(false);
}

/// `SteamAdmin.fetch(boolean cacheBust)`
pub fn fetch_cache_bust(cache_bust: bool) {
    if !Vars::steam() {
        return;
    }

    if cache_bust {
        // specific commit avoids the 5 minute cache on the /master/ ref
        Http::get(&format!("{}/repos/Anuken/MindustrySteamBans/commits?path=data.json&per_page=1", Vars::ghApi)).submit(|mut res| {
            // fetch latest commit from api
            let text = res.get_result_as_string();
            let sha = std::panic::catch_unwind(|| Jval::read(&text).as_array().0.first().get_string("sha")).ok();
            let url = match sha {
                Some(sha) => Vars::steamBansURLs[0].replace("master", &sha),
                None => {
                    Log::err("Failed to fetch latest commit", &[]);
                    Vars::steamBansURLs[0].to_string()
                }
            };
            Core::app_post(Box::new(move || fetch_impl(&url)));
            Ok(())
        });
    } else {
        fetch_impl(Vars::steamBansURLs[0]);
    }
}

fn fetch_impl(github_url: &str) {
    fetch_url(github_url, || fetch_url(Vars::steamBansURLs[1], || {}));
    if !SCHEDULED.with(|s| s.replace(true)) {
        Timer::schedule_runnable_interval(fetch, CHECK_INTERVAL, CHECK_INTERVAL);
    }
}

fn fetch_url(url: &str, fail: impl Fn() + Send + Sync + 'static) {
    Http::get(url)
        .error(move |t: HttpError| {
            Log::err("Failed to fetch Steam bans", &[&t.to_throwable().message.unwrap_or_default()]);
            fail();
        })
        .submit(|mut result| {
            let text = result.get_result_as_string();
            Core::app_post(Box::new(move || {
                let parsed = std::panic::catch_unwind(|| parse(&text));
                match parsed {
                    Ok(data) => {
                        // kick newly banned people immediately
                        let banned: Vec<String> = data.bans.iter().cloned().collect();
                        DATA.with(|d| *d.borrow_mut() = data);
                        Groups::player().each_filter(|p| banned.contains(&p.uuid()), |p| p.kick(KickReason::banned));
                    }
                    Err(_) => Log::err("Failed to parse Steam ban data", &[]),
                }
            }));
            Ok(())
        });
}

fn parse(text: &str) -> SteamAdminData {
    let root = Jval::read(text);
    let strings = |name: &str| -> HashSet<String> {
        root.get(name).map(|v| v.as_array().0.iter().map(|e| e.as_string()).collect()).unwrap_or_default()
    };
    SteamAdminData { bans: strings("bans"), admins: strings("admins") }
}

/// `SteamAdmin.isBanned(String id)`
pub fn is_banned(id: &str) -> bool {
    // bans are ignored with private lobbies
    if !id.starts_with("steam:") || !Core::settings().get_bool("steampublichost2") {
        return false;
    }
    DATA.with(|d| d.borrow().bans.contains(id.strip_prefix("steam:").unwrap_or(id)))
}

/// `SteamAdmin.isAdmin(String id)`
pub fn is_admin(id: &str) -> bool {
    if !id.starts_with("steam:") {
        return false;
    }
    DATA.with(|d| d.borrow().admins.contains(id.strip_prefix("steam:").unwrap_or(id)))
}

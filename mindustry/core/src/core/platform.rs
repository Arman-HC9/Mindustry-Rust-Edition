// port of: Mindustry-160.8/core/src/mindustry/core/Platform.java

// PORT-INCOMPLETE: `loadJar` (JAR mods are not supported), `createScripts`/`getScriptContext` (the JS scripting is ported with `mod/Scripts`),
// the Steam methods take no `Publishable` (the workshop is not ported).

//! Port notes: the interface becomes a trait with the Java default methods; `Vars.platform` is `Vars::platform()` (a shared
//! `Rc<dyn Platform>`, the default implementation being [`DefaultPlatform`]).

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::serialization::base64_coder::Base64Coder;

use crate::net::net::NetProvider;
use crate::ui::file_chooser::FileChooserParams;

/// `Platform`
pub trait Platform {
    /// Steam: Update lobby visibility.
    /// `updateLobby()`
    fn update_lobby(&self) {}

    /// Steam: Show multiplayer friend invite dialog.
    /// `inviteFriends()`
    fn invite_friends(&self) {}

    /// Steam: View a listing on the workshop by an ID.
    /// `viewListingID(String mapid)`
    fn view_listing_id(&self, _mapid: &str) {}

    /// Steam: Return external workshop maps to be loaded.
    /// `getWorkshopContent(Class<? extends Publishable> type)`
    fn get_workshop_content(&self) -> Vec<Fi> {
        Vec::new()
    }

    /// Steam: Open workshop for maps.
    /// `openWorkshop()`
    fn open_workshop(&self) {}

    /// Get the networking implementation.
    /// `getNet()`
    fn get_net(&self) -> Box<dyn NetProvider> {
        Box::new(crate::net::arc_net_provider::ArcNetProvider::new())
    }

    /// Update discord RPC.
    /// `updateRPC()`
    fn update_rpc(&self) {}

    /// Must be a base64 string 8 bytes in length.
    /// `getUUID()`
    fn get_uuid(&self) -> String {
        let settings = Core::settings();
        let uuid = settings.get_string("uuid").unwrap_or_default();
        if uuid.is_empty() {
            let mut result = [0i8; 8];
            arc_core::math::rand::Rand::new().next_bytes(&mut result);
            let bytes: Vec<u8> = result.iter().map(|b| *b as u8).collect();
            let uuid = Base64Coder::encode(&bytes);
            settings.put("uuid", uuid.clone());
            return uuid;
        }
        uuid
    }

    /// Only used for iOS: open the share menu for a map or save.
    /// `shareFile(Fi file)`
    fn share_file(&self, _file: &Fi) {}

    /// Do not call directly; use the builder pattern in [`crate::ui::file_chooser::FileChooser`].
    /// `showFileChooser(FileChooserParams params)`
    fn show_file_chooser(&self, _params: Rc<FileChooserParams>) {
        panic!("IllegalArgumentException: Not implemented on this platform!");
    }

    /// Hide the app. Android only.
    /// `hide()`
    fn hide(&self) {}

    /// Forces the app into landscape mode.
    /// `beginForceLandscape()`
    fn begin_force_landscape(&self) {}

    /// Stops forcing the app into landscape orientation.
    /// `endForceLandscape()`
    fn end_force_landscape(&self) {}
}

/// `new Platform(){}` (the default of `Vars.platform`)
#[derive(Default)]
pub struct DefaultPlatform;

impl Platform for DefaultPlatform {}

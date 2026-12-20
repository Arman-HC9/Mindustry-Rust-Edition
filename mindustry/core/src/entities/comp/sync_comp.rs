// port of: Mindustry-160.8/core/src/mindustry/entities/comp/SyncComp.java

// Port notes: the bodies of snapSync, snapInterpolation,
// readSync, writeSync, readSyncManual, writeSyncManual, afterSync and interpolate are generated (EntityIO, see
// entity_process.rs): the component declares them empty like the Java source.

use arc_core::rt::nio_typed::FloatBuffer;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry_attrs::*;

use crate::game::team::Team;
use crate::gen_::*;
use crate::vars::Vars;

#[implements(Entityc)]
#[component]
pub struct SyncComp {
    #[transient]
    last_updated: i64,
    #[transient]
    update_spacing: i64,
}

impl SyncComp {
    // all these method bodies are internally generated

    /// `snapSync()`
    pub fn snap_sync<E: Syncc + ?Sized>(_this: &E) {}

    /// `snapInterpolation()`
    pub fn snap_interpolation<E: Syncc + ?Sized>(_this: &E) {}

    /// `readSync(Reads read)`
    pub fn read_sync<E: Syncc + ?Sized>(_this: &E, _read: &mut Reads) {}

    /// `writeSync(Writes write)`
    pub fn write_sync<E: Syncc + ?Sized>(_this: &E, _write: &mut Writes) {}

    /// `readSyncManual(FloatBuffer buffer)`
    pub fn read_sync_manual<E: Syncc + ?Sized>(_this: &E, _buffer: &mut FloatBuffer) {}

    /// `writeSyncManual(FloatBuffer buffer)`
    pub fn write_sync_manual<E: Syncc + ?Sized>(_this: &E, _buffer: &mut FloatBuffer) {}

    /// `afterSync()`
    pub fn after_sync<E: Syncc + ?Sized>(_this: &E) {}

    /// `interpolate()`
    pub fn interpolate<E: Syncc + ?Sized>(_this: &E) {}

    /// `isSyncHidden(Team team)`
    pub fn is_sync_hidden<E: Syncc + ?Sized>(_this: &E, _team: &'static Team) -> bool {
        false
    }

    /// `handleSyncHidden()`
    pub fn handle_sync_hidden<E: Syncc + ?Sized>(_this: &E) {}

    /// `remove()`
    pub fn remove<E: Syncc + ?Sized>(this: &E) {
        // notify client of removal
        // (a missing `Vars.net` only happens in headless unit tests: nobody is a client then)
        if Vars::net_opt().is_some_and(|n| n.client()) {
            Vars::net_client().add_removed_entity(this.id());
        }
    }

    /// `update()`
    pub fn update<E: Syncc + ?Sized>(this: &E) {
        // interpolate the player if:
        // - this is a client and the entity is everything except the local player
        // - this is a server and the entity is a remote player
        if (Vars::net().client() && !this.is_local()) || this.is_remote() {
            this.interpolate();
        }
    }
}

// port of: Mindustry-160.8/core/src/mindustry/content/Loadouts.java

use std::rc::Rc;

use arc_core::rt::global::Global;

use crate::game::schematic::Schematic;
use crate::game::schematics::Schematics;

struct LoadoutsData {
    basic_shard: Option<Rc<Schematic>>,
    basic_foundation: Option<Rc<Schematic>>,
    basic_nucleus: Option<Rc<Schematic>>,
    basic_bastion: Option<Rc<Schematic>>,
}

static DATA: Global<LoadoutsData> =
    Global::lazy(|| LoadoutsData { basic_shard: None, basic_foundation: None, basic_nucleus: None, basic_bastion: None });

pub struct Loadouts;

impl Loadouts {
    pub fn basic_shard() -> Rc<Schematic> {
        DATA.get().basic_shard.clone().expect("Loadouts not loaded")
    }

    pub fn basic_foundation() -> Rc<Schematic> {
        DATA.get().basic_foundation.clone().expect("Loadouts not loaded")
    }

    pub fn basic_nucleus() -> Rc<Schematic> {
        DATA.get().basic_nucleus.clone().expect("Loadouts not loaded")
    }

    pub fn basic_bastion() -> Rc<Schematic> {
        DATA.get().basic_bastion.clone().expect("Loadouts not loaded")
    }

    pub fn basic_shard_opt() -> Option<Rc<Schematic>> {
        DATA.get().basic_shard.clone()
    }

    /// The static field `name` of the Java class.
    pub fn by_name(name: &str) -> Option<Rc<Schematic>> {
        let d = DATA.get();
        match name {
            "basicShard" => d.basic_shard.clone(),
            "basicFoundation" => d.basic_foundation.clone(),
            "basicNucleus" => d.basic_nucleus.clone(),
            "basicBastion" => d.basic_bastion.clone(),
            _ => None,
        }
    }

    pub fn load() {
        let d = DATA.get();
        d.basic_shard = Some(Rc::new(Schematics::read_base64("bXNjaAF4nGNgZmBmZmDJS8xNZZDJKCkpKLbS16/MLy0p1UtK1XcNi/Q3cKwwyqkyYOBOSS1OLsosKMnMz2NgYGDLSUxKzSlmYIqOZWTgSs4vStUtzkgsSgFKMYIQkAAAhSEXTA==")));
        d.basic_foundation = Some(Rc::new(Schematics::read_base64("bXNjaAF4nGNgYWBhZmDJS8xNZWBNSk3MK2bgTkktTi7KLCjJzM9jYGBgy0lMSs0pZmCKjmVk4E/OL0rVTcsvzUtJhMozghCQAACx6RHB")));
        d.basic_nucleus = Some(Rc::new(Schematics::read_base64("bXNjaAF4nA3CwQ2AIBAEwAXFjxRBA1ZkfCDcgwh3BiTG7iUzMDATZvaFYGOK7pPuLpYXa6QWarqfJAxVsGR/Um7Q+6Fgg1TauIdMvQFQgB7wAza8E4M=")));
        d.basic_bastion = Some(Rc::new(Schematics::read_base64("bXNjaAF4nGNgYWBhZmDJS8xNZWBNzMsEUtwpqcXJRZkFJZn5eQyClfmlCin5Cnn5JQqpFZnFJVwMbDmJSak5xQxM0bGMDDzJ+UWpukmJxWDVDAyMIAQkACMdFqE=")));
    }
}

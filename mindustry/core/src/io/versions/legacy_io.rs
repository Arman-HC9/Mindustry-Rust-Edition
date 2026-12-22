// port of: Mindustry-160.8/core/src/mindustry/io/versions/LegacyIO.java


//! Port notes: `readServers` returns the address and the port of the servers (the `Server` type belongs to the join dialog).

use arc_core::core::Core;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::log::Log;

/// `LegacyIO.unitMap`: maps old unit names to new ones.
pub fn unit_map() -> StringMap {
    StringMap::of(&[
        ("titan", &"mace"),
        ("chaos-array", &"scepter"),
        ("eradicator", &"reign"),
        ("eruptor", &"atrax"),
        ("wraith", &"flare"),
        ("ghoul", &"horizon"),
        ("revenant", &"zenith"),
        ("lich", &"antumbra"),
        ("reaper", &"eclipse"),
        ("draug", &"mono"),
        ("phantom", &"poly"),
        ("spirit", &"poly"),
    ])
}

/// `readServers()`: the servers of the old `server-list` setting.
pub fn read_servers() -> Vec<(String, i32)> {
    let mut arr = Vec::new();

    let result = arc_core::rt::throwable::try_catch(|| {
        let bytes = Core::settings().get_bytes("server-list").unwrap_or_default();
        let mut stream = arc_core::util::io::reads::Reads::new(arc_core::rt::jio::DataInputStream::new(std::io::Cursor::new(bytes)));

        let length = stream.i();
        if length > 0 {
            // name of type, irrelevant
            stream.str();

            for _ in 0..length {
                let ip = stream.str();
                let port = stream.i();
                arr.push((ip, port));
            }
        }
    });
    if let Err(e) = result {
        Log::err_throwable(&e);
    }
    arr
}

// port of: Mindustry-160.8/core/src/mindustry/net/Host.java

use crate::game::gamemode::Gamemode;
use crate::vars::Vars;

/// `Host`: a server found by discovery or ping.
#[derive(Clone, Debug)]
pub struct Host {
    pub name: String,
    pub address: String,
    pub mapname: String,
    pub description: String,
    pub wave: i32,
    pub players: i32,
    pub player_limit: i32,
    pub version: i32,
    pub version_type: String,
    pub mode: Gamemode,
    pub mode_name: Option<String>,
    pub ping: i32,
    pub port: i32,
}

impl Host {
    /// `Host(int ping, String name, String address, int port, String mapname, int wave, int players, int version, String versionType, Gamemode mode, int playerLimit, String description, String modeName)`
    #[allow(clippy::too_many_arguments)]
    pub fn new_port(ping: i32, name: String, address: String, port: i32, mapname: String, wave: i32, players: i32, version: i32, version_type: String, mode: Gamemode, player_limit: i32, description: String, mode_name: Option<String>) -> Host {
        Host { ping, name, address, port, mapname, wave, players, version, version_type, mode, player_limit, description, mode_name }
    }

    /// `Host(int ping, String name, String address, String mapname, int wave, int players, int version, String versionType, Gamemode mode, int playerLimit, String description, String modeName)`
    #[allow(clippy::too_many_arguments)]
    pub fn new(ping: i32, name: String, address: String, mapname: String, wave: i32, players: i32, version: i32, version_type: String, mode: Gamemode, player_limit: i32, description: String, mode_name: Option<String>) -> Host {
        Self::new_port(ping, name, address, Vars::port, mapname, wave, players, version, version_type, mode, player_limit, description, mode_name)
    }
}

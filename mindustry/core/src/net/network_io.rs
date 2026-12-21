// port of: Mindustry-160.8/core/src/mindustry/net/NetworkIO.java

use std::io;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::rt::jio::{DataInput, DataInputStream, DataOutput, DataOutputStream};
use arc_core::rt::nio::ByteBuffer;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;

use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::gen_::{Groups, Playerc};
use crate::io::json_io::JsonIO;
use crate::io::save_io::SaveIO;
use crate::io::save_read_state::SaveReadState;
use crate::mod_::data::data_asset::DataAssetRef;
use crate::mod_::data_asset_cache::DataAssetCache;
use crate::net::administration::Config;
use crate::net::host::Host;
use crate::vars::Vars;

/// `NetworkIO`
pub struct NetworkIO;

impl NetworkIO {
    /// `writeWorld(Player player, OutputStream os)`: the data of `os` is deflated by the caller (`FastDeflaterOutputStream`):
    /// here `os` receives the deflated bytes.
    pub fn write_world(player: &Rc<dyn Playerc>, os: &mut Vec<u8>) {
        let mut raw: Vec<u8> = Vec::new();
        Self::write_world_raw(player, &mut raw).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        let mut deflater = arc_core::util::io::fast_deflater_output_stream::FastDeflaterOutputStream::new(&mut *os);
        std::io::Write::write_all(&mut deflater, &raw).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        deflater.finish().unwrap_or_else(|e| panic!("RuntimeException: {e}"));
    }

    fn write_world_raw(player: &Rc<dyn Playerc>, out: &mut Vec<u8>) -> io::Result<()> {
        let mut stream = DataOutputStream::new(&mut *out);
        let state = Vars::state();
        // write all researched content to rules if hosting
        if state.is_campaign() {
            state.rules.researched.clear();
            for type_ in ContentType::all {
                for c in Vars::content().get_by(*type_).iter() {
                    if let Some(u) = c.as_unlockable() {
                        if u.unlocked() && u.tech_node.get().is_some() {
                            state.rules.researched.add(crate::ctype::unlockable_content::researched_key(*c));
                        }
                    }
                }
            }
        }

        let writer = SaveIO::get_save_writer();

        // data patches must be first, as rules can involve patched content
        writer.write_data_patches(&mut stream, false)?;

        use arc_core::rt::reflect::ToValue;
        stream.write_utf(&JsonIO::write(&state.rules.to_value()))?;
        stream.write_utf(&state.map_locales.to_json())?;
        writer.write_string_map(&mut stream, &state.map.as_ref().expect("map").tags.borrow())?;

        stream.write_int(state.wave)?;
        stream.write_float(state.wavetime)?;
        stream.write_double(state.tick)?;
        let (s0, s1) = crate::logic::global_vars::GlobalVars::with_rand(|r| (r.seed0, r.seed1));
        stream.write_long(s0)?;
        stream.write_long(s1)?;

        stream.write_int(player.id())?;
        {
            let mut w = Writes::new(&mut stream);
            player.write(&mut w);
        }

        writer.write_content_header(&mut stream)?;
        writer.write_map(&mut stream)?;
        // these three calls mimic what writeEntities has, except with a custom filter, which is a bit fragile
        writer.write_entity_mapping(&mut stream)?;
        writer.write_team_blocks(&mut stream)?;
        let team = player.team();
        if state.rules.fog {
            writer.write_world_entities_filter(&mut stream, Some(&|u: &Rc<dyn crate::gen_::Unitc>| !u.in_fog_to(team)))?;
        } else {
            writer.write_world_entities_filter(&mut stream, None)?;
        }

        writer.write_markers(&mut stream)?;
        writer.write_custom_chunks(&mut stream, true)?;
        Ok(())
    }

    /// `loadWorld(InputStream is)`
    pub fn load_world(is: impl std::io::Read) {
        let result = (|| -> io::Result<()> {
            let mut stream = DataInputStream::new(is);
            let writer = SaveIO::get_save_writer();
            Time::clear();
            let mut state0 = SaveReadState::new(Vars::world().context());
            writer.read_data_patches(&mut stream, &mut state0)?;

            use arc_core::rt::reflect::{FromValue, HasClass};
            let state = Vars::state();
            state.rules = crate::game::rules::Rules::from_value(&JsonIO::read(<crate::game::rules::Rules as HasClass>::class(), &stream.read_utf()?));
            state.map_locales = crate::type_::map_locales::MapLocales::from_json(&stream.read_utf()?);
            state.map = Some(crate::maps::map::Map::new_tags(writer.read_string_map(&mut stream)?));

            state.wave = stream.read_int()?;
            state.wavetime = stream.read_float()?;
            state.tick = stream.read_double()?;
            let (s0, s1) = (stream.read_long()?, stream.read_long()?);
            crate::logic::global_vars::GlobalVars::with_rand(|r| {
                r.seed0 = s0;
                r.seed1 = s1;
            });

            Groups::clear();
            let id = stream.read_int()?;
            let player = Vars::player();
            player.reset();
            {
                let mut read = Reads::new(&mut stream);
                player.read(&mut read);
            }
            player.set_id(id);
            player.add();

            let mut read_state = SaveReadState::new(Vars::world().context());

            writer.read_content_header(&mut stream)?;
            writer.read_map(&mut stream, &mut read_state)?;
            writer.read_entities(&mut stream, &mut read_state)?;
            writer.read_markers(&mut stream)?;
            writer.read_custom_chunks(&mut stream)?;

            let client = Vars::net_client();
            Groups::all().each(|e| client.add_removed_entity(e.id()));
            Groups::unit().each(|e| client.add_removed_entity(e.id()));
            Ok(())
        })();
        Vars::content().set_temporary_mapper(None);
        if let Err(e) = result {
            panic!("RuntimeException: {e}");
        }
    }

    /// `writeRequiredAssets(OutputStream os, Seq<DataAsset> assets)`
    /// (`assets` as their hashes: the assets belong to the main thread, this method runs in the executor)
    pub fn write_required_assets(out: &mut Vec<u8>, hashes: &[Vec<u8>]) {
        let mut raw = Vec::new();
        {
            let mut stream = DataOutputStream::new(&mut raw);
            let mut run = || -> io::Result<()> {
                stream.write_int(hashes.len() as i32)?;
                for hash in hashes {
                    stream.write_bytes(hash)?;
                }
                Ok(())
            };
            run().unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        }
        let mut deflater = arc_core::util::io::fast_deflater_output_stream::FastDeflaterOutputStream::new(&mut *out);
        std::io::Write::write_all(&mut deflater, &raw).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        deflater.finish().unwrap_or_else(|e| panic!("RuntimeException: {e}"));
    }

    /// `readRequiredAssets(InputStream is)`
    pub fn read_required_assets(is: impl std::io::Read) -> Vec<String> {
        let run = || -> io::Result<Vec<String>> {
            let mut result = Vec::new();
            let mut bytes = [0u8; 32];
            let mut stream = DataInputStream::new(is);
            let amount = stream.read_int()?;
            for _ in 0..amount {
                stream.read_fully(&mut bytes)?;
                result.push(DataAssetCache::encode_hash(&bytes));
            }
            Ok(result)
        };
        run().unwrap_or_else(|e| panic!("RuntimeException: {e}"))
    }

    /// The hashes that `write_required_assets` sends.
    pub fn asset_hashes(assets: &[DataAssetRef]) -> Vec<Vec<u8>> {
        assets
            .iter()
            .map(|asset| {
                let a = asset.borrow();
                a.base().byte_hash.as_ref().unwrap_or_else(|| panic!("RuntimeException: Invalid asset (missing hash): {}", a.base().path)).to_vec()
            })
            .collect()
    }

    /// `writeAssets(OutputStream os, Seq<DataAsset> assets)` (`files`: the cache files of the assets)
    pub fn write_assets(os: &mut Vec<u8>, files: &[arc_core::files::fi::Fi]) {
        let mut stream = DataOutputStream::new(&mut *os);
        let mut run = || -> io::Result<()> {
            stream.write_int(files.len() as i32)?;
            for file in files {
                let bytes = file.read_bytes();
                stream.write_int(bytes.len() as i32)?;
                stream.write_bytes(&bytes)?;
            }
            Ok(())
        };
        run().unwrap_or_else(|e| panic!("RuntimeException: {e}"));
    }

    /// `loadAssets(InputStream is)`
    pub fn load_assets(is: impl std::io::Read) -> io::Result<()> {
        let mut stream = DataInputStream::new(is);
        let amount = stream.read_int()?;
        for _ in 0..amount {
            let len = stream.read_int()?;
            let mut bytes = vec![0u8; len as usize];
            stream.read_fully(&mut bytes)?;
            Vars::asset_cache().add(&bytes);
        }
        Ok(())
    }

    /// `packTexture(OutputStream os, String name, byte[] pngData)`
    pub fn pack_texture(os: &mut Vec<u8>, name: &str, png_data: &[u8]) {
        let mut stream = DataOutputStream::new(&mut *os);
        let mut run = || -> io::Result<()> {
            stream.write_utf(name)?;
            stream.write_int(png_data.len() as i32)?;
            stream.write_bytes(png_data)
        };
        run().unwrap_or_else(|e| panic!("RuntimeException: {e}"));
    }

    /// `writeServerData()`
    pub fn write_server_data() -> ByteBuffer {
        let state = Vars::state();
        let name = if Vars::headless() { Config::server_name().string() } else { Vars::player().name() };
        let description = if Vars::headless() && Config::desc().string() != "off" { Config::desc().string() } else { String::new() };
        let map = state.map.as_ref().map_or_else(String::new, |m| m.name());

        let mut buffer = ByteBuffer::allocate(500);

        Self::write_string_max(&mut buffer, &name, 100);
        Self::write_string_max(&mut buffer, &map, 64);

        buffer.put_int(Core::settings().get_int_or("totalPlayers", Groups::player().size()));
        buffer.put_int(state.wave);
        buffer.put_int(crate::core::version::Version::get().build);
        Self::write_string(&mut buffer, &crate::core::version::Version::get().type_);

        buffer.put(state.rules.mode().ordinal() as i8);
        buffer.put_int(Vars::net_server_admins().get_player_limit());

        Self::write_string_max(&mut buffer, &description, 100);
        Self::write_string_max(&mut buffer, state.rules.mode_name.as_deref().unwrap_or(""), 50);
        buffer.put_short(Core::settings().get_int_or("port", Vars::port) as i16);
        buffer
    }

    /// `readServerData(int ping, String hostAddress, ByteBuffer buffer)`
    pub fn read_server_data(ping: i32, host_address: &str, buffer: &mut ByteBuffer) -> Host {
        let host = Self::read_string(buffer);
        let map = Self::read_string(buffer);

        let players = buffer.get_int();
        let wave = buffer.get_int();
        let version = buffer.get_int();
        let vertype = Self::read_string(buffer);

        let mode = buffer.get();
        let all = crate::game::gamemode::Gamemode::all;
        let gamemode = all[if (mode as usize) < all.len() && mode >= 0 { mode as usize } else { 0 }];
        let limit = buffer.get_int();

        let description = Self::read_string(buffer);
        let mode_name = Self::read_string(buffer);
        let port = buffer.get_short();
        let host_port = if port != 0 { port as i32 } else { Vars::port };

        Host::new_port(ping, host, host_address.to_string(), host_port, map, wave, players, version, vertype, gamemode, limit, description, if mode_name.is_empty() { None } else { Some(mode_name) })
    }

    /// `writeString(ByteBuffer buffer, String string, int maxlen)`
    fn write_string_max(buffer: &mut ByteBuffer, string: &str, maxlen: usize) {
        let mut bytes = string.as_bytes();
        // todo truncating this way may lead to wierd encoding errors at the ends of strings...
        if bytes.len() > maxlen {
            bytes = &bytes[..maxlen];
        }

        buffer.put(bytes.len() as i8);
        buffer.put_bytes(bytes);
    }

    /// `writeString(ByteBuffer buffer, String string)`
    fn write_string(buffer: &mut ByteBuffer, string: &str) {
        Self::write_string_max(buffer, string, 32);
    }

    /// `readString(ByteBuffer buffer)`
    fn read_string(buffer: &mut ByteBuffer) -> String {
        let length = (buffer.get() as u8) as usize;
        let mut bytes = vec![0u8; length];
        buffer.get_bytes(&mut bytes);
        arc_core::rt::charset::Charset::Utf8.decode(&bytes)
    }
}

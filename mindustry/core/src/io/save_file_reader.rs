// port of: Mindustry-160.8/core/src/mindustry/io/SaveFileReader.java

//! Port notes: Java's abstract class `SaveFileReader` is the trait `SaveFileReader` (the chunk helpers are default methods,
//! implemented for every `SaveVersionT`); the `abstract read/write` live in `SaveVersionT`. Java reuses two byte buffers
//! for nested chunks: here every chunk is written to a fresh buffer (same bytes).

//! Port notes: `ObjectMap.of(...)` tables only used for lookups: static slices.

/// `fallback`: names of removed or renamed blocks, mapped to their replacement.
pub const FALLBACK: &[(&str, &str)] = &[
    ("dart-mech-pad", "legacy-mech-pad"),
    ("dart-ship-pad", "legacy-mech-pad"),
    ("javelin-ship-pad", "legacy-mech-pad"),
    ("trident-ship-pad", "legacy-mech-pad"),
    ("glaive-ship-pad", "legacy-mech-pad"),
    ("alpha-mech-pad", "legacy-mech-pad"),
    ("tau-mech-pad", "legacy-mech-pad"),
    ("omega-mech-pad", "legacy-mech-pad"),
    ("delta-mech-pad", "legacy-mech-pad"),
    ("draug-factory", "legacy-unit-factory"),
    ("spirit-factory", "legacy-unit-factory"),
    ("phantom-factory", "legacy-unit-factory"),
    ("wraith-factory", "legacy-unit-factory"),
    ("ghoul-factory", "legacy-unit-factory-air"),
    ("revenant-factory", "legacy-unit-factory-air"),
    ("dagger-factory", "legacy-unit-factory"),
    ("crawler-factory", "legacy-unit-factory"),
    ("titan-factory", "legacy-unit-factory-ground"),
    ("fortress-factory", "legacy-unit-factory-ground"),
    ("mass-conveyor", "payload-conveyor"),
    ("vestige", "scepter"),
    ("turbine-generator", "steam-generator"),
    ("rocks", "stone-wall"),
    ("sporerocks", "spore-wall"),
    ("icerocks", "ice-wall"),
    ("dunerocks", "dune-wall"),
    ("sandrocks", "sand-wall"),
    ("shalerocks", "shale-wall"),
    ("snowrocks", "snow-wall"),
    ("saltrocks", "salt-wall"),
    ("dirtwall", "dirt-wall"),
    ("ignarock", "basalt"),
    ("holostone", "dacite"),
    ("holostone-wall", "dacite-wall"),
    ("rock", "boulder"),
    ("snowrock", "snow-boulder"),
    ("cliffs", "stone-wall"),
    ("craters", "crater-stone"),
    ("deepwater", "deep-water"),
    ("water", "shallow-water"),
    ("sand", "sand-floor"),
    ("slag", "molten-slag"),
    ("cryofluidmixer", "cryofluid-mixer"),
    ("block-forge", "constructor"),
    ("block-unloader", "payload-unloader"),
    ("block-loader", "payload-loader"),
    ("thermal-pump", "impulse-pump"),
    ("alloy-smelter", "surge-smelter"),
    ("steam-vent", "rhyolite-vent"),
    ("fabricator", "tank-fabricator"),
    ("basic-reconstructor", "refabricator"),
];

/// `modContentNameMap`
pub const MOD_CONTENT_NAME_MAP: &[(&str, &str)] = &[
    ("craters", "crater-stone"),
    ("deepwater", "deep-water"),
    ("water", "shallow-water"),
    ("slag", "molten-slag"),
];

use std::io;

use arc_core::rt::jio::{DataInput, DataInputStream, DataOutput};
use arc_core::struct_::string_map::StringMap;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

/// `SaveFileReader.CustomChunk`
pub trait CustomChunk {
    /// `write(DataOutput stream)`
    fn write(&self, stream: &mut dyn DataOutput) -> io::Result<()>;

    /// `read(DataInput stream)`
    fn read(&self, stream: &mut dyn DataInput) -> io::Result<()>;

    /// `read(DataInput stream, int length)`
    fn read_length(&self, stream: &mut dyn DataInput, _length: i32) -> io::Result<()> {
        self.read(stream)
    }

    /// @return whether this chunk is enabled at all
    /// `shouldWrite()`
    fn should_write(&self) -> bool {
        true
    }

    /// @return whether this chunk should be written to connecting clients (default true)
    /// `writeNet()`
    fn write_net(&self) -> bool {
        true
    }
}

/// `SaveFileReader` (the instance methods)
pub trait SaveFileReaderT {
    /// Reads a region (a chunk) and checks that its reader consumed exactly the chunk length. Java counts the bytes read
    /// from the underlying stream with a `CounterInputStream`; here the chunk is read whole and handed to the reader as a
    /// bounded stream, so the count is the position in the chunk.
    /// `readRegion(String name, DataInput stream, CounterInputStream counter, IORunner<DataInput> cons)`
    fn read_region(&self, name: &str, stream: &mut dyn DataInput, cons: &mut dyn FnMut(&mut dyn DataInput) -> io::Result<()>) -> io::Result<()> {
        let length = stream.read_int()?;
        let mut bytes = vec![0u8; length.max(0) as usize];
        stream.read_fully(&mut bytes)?;
        let mut cursor = arc_core::rt::jio::DataInputStream::new(io::Cursor::new(bytes));
        cons(&mut cursor).map_err(|e| io::Error::other(format!("Error reading region \"{name}\".: {e}")))?;
        let consumed = cursor.into_inner().position() as i32;

        if length != consumed {
            return Err(io::Error::other(format!("Error reading region \"{name}\": read length mismatch. Expected: {length}; Actual: {consumed}")));
        }
        Ok(())
    }

    /// `writeRegion(String name, DataOutput stream, IORunner<DataOutput> cons)`
    fn write_region(&self, name: &str, stream: &mut dyn DataOutput, cons: &mut dyn FnMut(&mut dyn DataOutput) -> io::Result<()>) -> io::Result<()> {
        self.write_chunk(stream, &mut |writes| cons(&mut *writes.output))
            .map_err(|e| io::Error::other(format!("Error writing region \"{name}\".: {e}")))
    }

    /// Write a chunk of input to the stream. An integer of some length is written first, followed by the data.
    /// `writeChunk(DataOutput output, IORunner<Writes> runner)`
    fn write_chunk(&self, output: &mut dyn DataOutput, runner: &mut dyn FnMut(&mut Writes) -> io::Result<()>) -> io::Result<()> {
        let mut buffer: Vec<u8> = Vec::new();
        {
            let mut writes = Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut buffer));
            runner(&mut writes)?;
        }

        // write the length of the stream contents as an int, then write the contents
        output.write_int(buffer.len() as i32)?;
        output.write_bytes(&buffer)
    }

    /// Reads a chunk of some length. Use the runner for reading to catch more descriptive errors.
    /// `readChunk(DataInput input, IORunnerLength<DataInput> runner)`
    fn read_chunk(&self, input: &mut dyn DataInput, runner: &mut dyn FnMut(&mut dyn DataInput, i32) -> io::Result<()>) -> io::Result<i32> {
        let length = input.read_int()?;
        runner(input, length)?;
        Ok(length)
    }

    /// Reads a chunk of some length. Use the runner for reading to catch more descriptive errors.
    /// `readChunkReads(DataInput input, IORunnerLength<Reads> runner)`
    ///
    /// Deviation from Java (which hands the raw stream to the runner and desynchronizes when a reader under- or
    /// over-reads): the chunk is read whole and the runner gets a bounded view, the unread rest is discarded. It matches Java
    /// for every well-formed chunk; it localizes the damage of a reader that does not consume its chunk (e.g. blocks whose
    /// `read` is not ported yet).
    fn read_chunk_reads(&self, input: &mut dyn DataInput, runner: &mut dyn FnMut(&mut Reads, i32) -> io::Result<()>) -> io::Result<i32> {
        self.read_chunk(input, &mut |in_, length| {
            let mut bytes = vec![0u8; length.max(0) as usize];
            in_.read_fully(&mut bytes)?;
            let mut cursor = arc_core::rt::jio::DataInputStream::new(io::Cursor::new(bytes));
            let mut reads = Reads::new(&mut cursor);
            runner(&mut reads, length)
        })
    }

    /// Skip a chunk completely, discarding the bytes.
    /// `skipChunk(DataInput input)`
    fn skip_chunk(&self, input: &mut dyn DataInput) -> io::Result<()> {
        let length = input.read_int()?;
        let skipped = input.skip_bytes(length)?;
        if length != skipped {
            return Err(io::Error::other(format!("Could not skip bytes. Expected length: {length}; Actual length: {skipped}")));
        }
        Ok(())
    }

    /// Reads a legacy chunk where the length is only 2 bytes.
    /// `readLegacyShortChunk(DataInput input, IORunnerLength<Reads> runner)`
    fn read_legacy_short_chunk(&self, input: &mut dyn DataInput, runner: &mut dyn FnMut(&mut Reads, i32) -> io::Result<()>) -> io::Result<i32> {
        // like `readChunkReads`: the chunk is read whole and the reader gets a bounded view
        let length = input.read_unsigned_short()?;
        let mut bytes = vec![0u8; length as usize];
        input.read_fully(&mut bytes)?;
        let mut cursor = arc_core::rt::jio::DataInputStream::new(io::Cursor::new(bytes));
        let mut reads = Reads::new(&mut cursor);
        runner(&mut reads, length)?;
        Ok(length)
    }

    /// Skip a legacy chunk completely, discarding the bytes.
    /// `skipLegacyShortChunk(DataInput input)`
    fn skip_legacy_short_chunk(&self, input: &mut dyn DataInput) -> io::Result<()> {
        // the bytes were already consumed by `read_legacy_short_chunk` (bounded view)
        self.read_legacy_short_chunk(input, &mut |_, _| Ok(()))?;
        Ok(())
    }

    /// `writeStringMap(DataOutput stream, ObjectMap<String, String> map)`
    fn write_string_map(&self, stream: &mut dyn DataOutput, map: &StringMap) -> io::Result<()> {
        stream.write_short(map.size())?;
        for (k, v) in map.entries() {
            stream.write_utf(k)?;
            stream.write_utf(v)?;
        }
        Ok(())
    }

    /// `readStringMap(DataInput stream)`
    fn read_string_map(&self, stream: &mut dyn DataInput) -> io::Result<StringMap> {
        let mut map = StringMap::new();
        let size = stream.read_short()?;
        for _ in 0..size {
            let k = stream.read_utf()?;
            let v = stream.read_utf()?;
            map.put(k, v);
        }
        Ok(map)
    }
}

#[allow(dead_code)]
fn _unused(_: &DataInputStream<&[u8]>) {}

/// `SaveFileReader` (the static tables)
pub struct SaveFileReader;

impl SaveFileReader {
    /// `fallback.get(name, name)`
    pub fn fallback(name: &str) -> &str {
        FALLBACK.iter().find(|(k, _)| *k == name).map_or(name, |(_, v)| v)
    }

    /// `modContentNameMap.get(name)`
    pub fn mod_content_name(name: &str) -> Option<&'static str> {
        MOD_CONTENT_NAME_MAP.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
    }

    /// `mapFallback(String name)`
    pub fn map_fallback(name: &str) -> String {
        Self::fallback(name).to_string()
    }
}

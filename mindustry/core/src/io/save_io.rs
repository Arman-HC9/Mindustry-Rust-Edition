// port of: Mindustry-160.8/core/src/mindustry/io/SaveIO.java

//! Port notes: Java's `CounterInputStream` is not needed (`SaveFileReaderT::read_region` reads each chunk whole). Errors are
//! `SaveException` (a `RuntimeException` wrapping the cause).

use std::io::{self, Read};
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::rt::jio::{DataInput, DataInputStream, DataOutput, DataOutputStream};
use arc_core::rt::zip::InflaterInputStream;
use arc_core::util::io::fast_deflater_output_stream::FastDeflaterOutputStream;
use arc_core::util::log::Log;

use crate::game::event_type::{RulesLoadEvent, SaveLoadEvent, SaveWriteEvent};
use crate::io::save_meta::SaveMeta;
use crate::io::save_options::SaveOptions;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::io::versions::*;
use crate::vars::Vars;
use crate::world::world_context::WorldContext;

/// Save format header.
pub const HEADER: [u8; 4] = *b"MSAV";

/// `SaveIO.SaveException`
#[derive(Debug)]
pub struct SaveException(pub String);

impl std::fmt::Display for SaveException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for SaveException {}

/// `SaveException(Throwable throwable)`: a `RuntimeException` with its cause
impl From<SaveException> for arc_core::rt::throwable::Throwable {
    fn from(e: SaveException) -> Self {
        let cause = arc_core::rt::throwable::Throwable::from(e.0);
        arc_core::rt::throwable::Throwable::new("mindustry.io.SaveIO$SaveException", Some(&cause.to_string())).with_cause(cause)
    }
}

/// `SaveIO`
pub struct SaveIO;

impl SaveIO {
    /// `versionArray`
    pub fn version_array() -> Vec<Box<dyn SaveVersionT>> {
        vec![
            Box::new(save1::Save1),
            Box::new(save2::Save2),
            Box::new(save3::Save3),
            Box::new(save4::Save4),
            Box::new(save5::Save5),
            Box::new(save6::Save6),
            Box::new(save7::Save7),
            Box::new(save8::Save8),
            Box::new(save9::Save9),
            Box::new(save10::Save10),
            Box::new(save11::Save11),
            Box::new(save12::Save12),
            Box::new(save13::Save13),
        ]
    }

    /// `getSaveWriter()`
    pub fn get_save_writer() -> Box<dyn SaveVersionT> {
        Box::new(save13::Save13)
    }

    /// `getSaveWriter(int version)`
    pub fn get_save_writer_version(version: i32) -> Option<Box<dyn SaveVersionT>> {
        Self::version_array().into_iter().find(|v| v.version() == version)
    }

    /// `save(Fi file)`
    pub fn save(file: &Fi) {
        Self::save_options(file, &SaveOptions::new());
    }

    /// `save(Fi file, SaveOptions options)`
    pub fn save_options(file: &Fi, options: &SaveOptions) {
        let exists = file.exists();
        if exists {
            file.move_to(&Self::backup_file_for(file));
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Self::write_file(file, options)));
        if let Err(e) = result {
            if exists {
                Self::backup_file_for(file).move_to(file);
            }
            std::panic::resume_unwind(e);
        }
    }

    /// `getStream(Fi file)`
    pub fn get_stream(file: &Fi) -> DataInputStream<InflaterInputStream<Box<dyn Read + Send>>> {
        DataInputStream::new(InflaterInputStream::new(file.read()))
    }

    /// `getBackupStream(Fi file)`
    pub fn get_backup_stream(file: &Fi) -> DataInputStream<InflaterInputStream<Box<dyn Read + Send>>> {
        DataInputStream::new(InflaterInputStream::new(Self::backup_file_for(file).read()))
    }

    /// `isSaveValid(Fi file)`
    pub fn is_save_valid(file: &Fi) -> bool {
        Self::is_save_file_valid(file) || Self::is_save_file_valid(&Self::backup_file_for(file))
    }

    /// `isSaveFileValid(Fi file)`
    fn is_save_file_valid(file: &Fi) -> bool {
        // `catch(Throwable e)`: a JSON error is a panic here
        match arc_core::rt::throwable::try_catch(|| {
            let mut stream = Self::get_stream(file);
            Self::get_meta_stream(&mut stream).map_err(|e| e.0)
        }) {
            Ok(Ok(_)) => true,
            Ok(Err(e)) => {
                Log::debug("Invalid save @: @", &[&file.name(), &e]);
                false
            }
            Err(t) => {
                Log::debug("Invalid save @: @", &[&file.name(), &t]);
                false
            }
        }
    }

    /// `isSaveValid(DataInputStream stream)`
    pub fn is_save_valid_stream(stream: &mut dyn DataInput) -> bool {
        arc_core::rt::throwable::try_catch(|| Self::get_meta_stream(stream).is_ok()).unwrap_or(false)
    }

    /// `getMeta(Fi file)`
    pub fn get_meta(file: &Fi) -> Result<SaveMeta, SaveException> {
        // `catch(Throwable e)`: a JSON error is a panic here
        let first = arc_core::rt::throwable::try_catch(|| {
            let mut stream = Self::get_stream(file);
            Self::get_meta_stream(&mut stream)
        });
        match first {
            Ok(Ok(m)) => Ok(m),
            other => {
                match other {
                    Ok(Err(e)) => Log::err("@", &[&e]),
                    Err(t) => Log::err("@", &[&t]),
                    Ok(Ok(_)) => {}
                }
                let mut backup = Self::get_backup_stream(file);
                Self::get_meta_stream(&mut backup)
            }
        }
    }

    /// `getMeta(DataInputStream stream)`
    pub fn get_meta_stream(stream: &mut dyn DataInput) -> Result<SaveMeta, SaveException> {
        let mut run = || -> io::Result<SaveMeta> {
            Self::read_header(stream)?;
            let version = stream.read_int()?;
            let ver = Self::get_save_writer_version(version)
                .ok_or_else(|| io::Error::other(format!("Unknown save version: {version}. Are you trying to load a save from a newer version?")))?;

            ver.get_meta(stream)
        };
        run().map_err(|e| SaveException(format!("RuntimeException: {e}")))
    }

    /// `fileFor(int slot)`
    pub fn file_for(slot: i32) -> Fi {
        Vars::save_directory().child(&format!("{}.{}", slot, Vars::saveExtension))
    }

    /// `backupFileFor(Fi file)`
    pub fn backup_file_for(file: &Fi) -> Fi {
        file.sibling(&format!("{}-backup.{}", file.name(), file.extension()))
    }

    /// `write(Fi file, SaveOptions options)`
    pub fn write_file(file: &Fi, options: &SaveOptions) {
        Self::write(FastDeflaterOutputStream::new(file.write()), options);
    }

    /// `write(Fi file)`
    pub fn write_file_default(file: &Fi) {
        Self::write_file(file, &SaveOptions::new());
    }

    /// `write(OutputStream os, SaveOptions options)`
    pub fn write<W: std::io::Write>(os: W, options: &SaveOptions) {
        let mut stream = DataOutputStream::new(os);
        let mut run = || -> io::Result<()> {
            Events::fire(&SaveWriteEvent);
            let ver = Self::get_version();

            stream.write_bytes(&HEADER)?;
            stream.write_int(ver.version())?;
            ver.write(&mut stream, options)?;
            stream.flush()
        };
        if let Err(e) = run() {
            panic!("RuntimeException: {e}");
        }
    }

    /// `load(String saveName)`
    pub fn load_name(save_name: &str) -> Result<(), SaveException> {
        Self::load(&Vars::save_directory().child(&format!("{save_name}.msav")))
    }

    /// `load(Fi file)`
    pub fn load(file: &Fi) -> Result<(), SaveException> {
        Self::load_context(file, Vars::world().context())
    }

    /// `load(Fi file, WorldContext context)`
    pub fn load_context(file: &Fi, context: Rc<dyn WorldContext>) -> Result<(), SaveException> {
        // try and load; if any exception at all occurs
        match Self::load_stream(InflaterInputStream::new(file.read()), context.clone()) {
            Ok(()) => Ok(()),
            Err(e) => {
                Log::err("@", &[&e]);
                let backup = file.sibling(&format!("{}-backup.{}", file.name(), file.extension()));
                if backup.exists() {
                    Self::load_stream(InflaterInputStream::new(backup.read()), context)
                } else {
                    Err(SaveException(e.0))
                }
            }
        }
    }

    /// Loads from a deflated (!) input stream.
    /// `load(InputStream is, WorldContext context)`
    pub fn load_stream<R: Read>(is: R, context: Rc<dyn WorldContext>) -> Result<(), SaveException> {
        let mut stream = DataInputStream::new(is);
        let result = (|| -> io::Result<()> {
            Vars::logic().reset();
            Self::read_header(&mut stream)?;
            let version = stream.read_int()?;
            let ver = Self::get_save_writer_version(version)
                .ok_or_else(|| io::Error::other(format!("Unknown save version: {version}. Are you trying to load a save from a newer version?")))?;

            let is_map = context.is_map();
            let mut state = SaveReadState::new(context);
            ver.read(&mut stream, &mut state)?;
            Events::fire(&SaveLoadEvent { is_map });

            // this gets handled elsewhere when starting a new game or loading a sector
            if !is_map && !Vars::state().is_campaign() {
                Events::fire(&RulesLoadEvent { from_save: true });
            }
            Ok(())
        })();
        Vars::world().set_generating(false);
        Vars::content().set_temporary_mapper(None);
        result.map_err(|e| SaveException(format!("{e}")))
    }

    /// `getVersion()`
    pub fn get_version() -> Box<dyn SaveVersionT> {
        Self::get_save_writer()
    }

    /// `readHeader(DataInput input)`
    pub fn read_header(input: &mut dyn DataInput) -> io::Result<()> {
        let mut bytes = [0u8; 4];
        input.read_fully(&mut bytes)?;
        if bytes != HEADER {
            return Err(io::Error::other(format!("Incorrect header! Expecting: {:?}; Actual: {:?}", HEADER.map(|b| b as i8), bytes.map(|b| b as i8))));
        }
        Ok(())
    }
}

// port of: Arc-160.8/arc-core/src/arc/Settings.java

//! Persistent key/value settings, stored in `settings.bin` in the data directory.
//!
//! File format (identical to Java; optionally zlib-compressed, detected from the first two bytes):
//! `int count`, then for each entry: `writeUTF(key)`, `byte type`, value — `0` boolean, `1` int, `2` long, `3` float,
//! `4` `writeUTF` string, `5` `int length` + bytes. Entries are written in `java.util.HashMap` iteration order
//! ([`JHashMap`]), so the bytes match the Java output.
//!
//! Port notes:
//! - `Object` values are [`SettingValue`]; Java's `(float)get(...)` casts panic with a `ClassCastException` on a type
//!   mismatch, like Java.
//! - `synchronized`: the backup task runs on a "Settings Backup" worker thread (a one-thread executor) and shares a lock
//!   with `loadValues`/`saveValues`; everything else is main-thread only.
//! - `putJson`/`getJson` use [`Json`] with reflection [`Value`]s.

use std::io::{self, BufReader, Cursor, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};

use crate::core::Core;
use crate::files::fi::Fi;
use crate::rt::jhash_map::JHashMap;
use crate::rt::jio::{exception_text, DataInput, DataInputStream, DataOutput, DataOutputStream};
use crate::rt::reflect::{Class, Value};
use crate::rt::throwable::Throwable;
use crate::rt::zip::InflaterInputStream;
use crate::struct_::object_map::ObjectMap;
use crate::struct_::seq::Seq;
use crate::util::io::fast_deflater_output_stream::FastDeflaterOutputStream;
use crate::util::log::Log;
use crate::util::os::OS;
use crate::util::serialization::json::Json;
use crate::util::serialization::ub_json_reader::UBJsonReader;
use crate::util::serialization::ub_json_writer::UBJsonWriter;
use crate::util::time::Time;

pub const TYPE_BOOL: i8 = 0;
pub const TYPE_INT: i8 = 1;
pub const TYPE_LONG: i8 = 2;
pub const TYPE_FLOAT: i8 = 3;
pub const TYPE_STRING: i8 = 4;
pub const TYPE_BINARY: i8 = 5;
pub const MAX_BACKUPS: i32 = 10;
pub const MIN_BACKUP_INTERVAL_MS: i64 = 1000 * 60 * 2;

/// A value storable in the settings (`Boolean`, `Integer`, `Long`, `Float`, `String` or `byte[]`).
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Int(i32),
    Long(i64),
    Float(f32),
    Str(String),
    Bytes(Vec<u8>),
}

impl SettingValue {
    /// The Java class name, for `ClassCastException` messages.
    pub fn class_name(&self) -> &'static str {
        match self {
            SettingValue::Bool(_) => "java.lang.Boolean",
            SettingValue::Int(_) => "java.lang.Integer",
            SettingValue::Long(_) => "java.lang.Long",
            SettingValue::Float(_) => "java.lang.Float",
            SettingValue::Str(_) => "java.lang.String",
            SettingValue::Bytes(_) => "[B",
        }
    }

    fn cast_fail(&self, to: &str) -> ! {
        panic!("ClassCastException: class {} cannot be cast to class {}", self.class_name(), to)
    }

    /// `(float)value`
    pub fn as_float(&self) -> f32 {
        match self {
            SettingValue::Float(f) => *f,
            _ => self.cast_fail("java.lang.Float"),
        }
    }

    /// `(int)value`
    pub fn as_int(&self) -> i32 {
        match self {
            SettingValue::Int(i) => *i,
            _ => self.cast_fail("java.lang.Integer"),
        }
    }

    /// `(long)value`
    pub fn as_long(&self) -> i64 {
        match self {
            SettingValue::Long(l) => *l,
            _ => self.cast_fail("java.lang.Long"),
        }
    }

    /// `(boolean)value`
    pub fn as_bool(&self) -> bool {
        match self {
            SettingValue::Bool(b) => *b,
            _ => self.cast_fail("java.lang.Boolean"),
        }
    }

    /// `(String)value`
    pub fn as_str(&self) -> &str {
        match self {
            SettingValue::Str(s) => s,
            _ => self.cast_fail("java.lang.String"),
        }
    }

    /// `(byte[])value`
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            SettingValue::Bytes(b) => b,
            _ => self.cast_fail("[B"),
        }
    }
}

impl From<bool> for SettingValue {
    fn from(v: bool) -> Self {
        SettingValue::Bool(v)
    }
}
impl From<i32> for SettingValue {
    fn from(v: i32) -> Self {
        SettingValue::Int(v)
    }
}
impl From<i64> for SettingValue {
    fn from(v: i64) -> Self {
        SettingValue::Long(v)
    }
}
impl From<f32> for SettingValue {
    fn from(v: f32) -> Self {
        SettingValue::Float(v)
    }
}
impl From<String> for SettingValue {
    fn from(v: String) -> Self {
        SettingValue::Str(v)
    }
}
impl From<&str> for SettingValue {
    fn from(v: &str) -> Self {
        SettingValue::Str(v.to_string())
    }
}
impl From<Vec<u8>> for SettingValue {
    fn from(v: Vec<u8>) -> Self {
        SettingValue::Bytes(v)
    }
}
impl From<&[u8]> for SettingValue {
    fn from(v: &[u8]) -> Self {
        SettingValue::Bytes(v.to_vec())
    }
}

type Job = Box<dyn FnOnce() + Send>;

/// `Cons<Throwable>`
pub type ErrorHandler = Rc<dyn Fn(&Throwable)>;

/// Runs `f`, turning a panic into a `Throwable` (Java `catch(Throwable)`).
fn attempt<T>(f: impl FnOnce() -> Result<T, Throwable>) -> Result<T, Throwable> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(payload) => Err(Throwable::from_panic(payload.as_ref())),
    }
}

fn io_exception(msg: impl Into<String>) -> io::Error {
    io::Error::other(format!("IOException: {}", msg.into()))
}

/// The Java exception corresponding to an I/O error (`EOFException`, `IOException`...).
fn io_throwable(e: io::Error) -> Throwable {
    let text = exception_text(&e);
    match text.split_once(": ") {
        Some((class, msg)) => Throwable::new(class, Some(msg)),
        None => Throwable::new(&text, None),
    }
}

pub struct Settings {
    //general state data
    pub data_directory: Option<Fi>,
    pub app_name: String,
    pub defaults: ObjectMap<String, SettingValue>,
    pub values: JHashMap<String, SettingValue>,
    pub modified: bool,
    pub error_handler: Option<ErrorHandler>,
    pub has_errored: bool,
    pub should_autosave: bool,
    pub loaded: bool,
    pub write_compressed: bool,
    /// Subclass override of `load()` (e.g. `MockSettings`).
    pub load_override: Option<fn(&mut Settings)>,
    /// Subclass override of `forceSave()` (e.g. `MockSettings`).
    pub force_save_override: Option<fn(&mut Settings)>,
    last_backup_time: i64,
    /// `Threads.executor("Settings Backup", 1)`, started on first use.
    executor: Option<Sender<Job>>,
    /// The monitor of `synchronized` blocks shared with the backup thread.
    lock: Arc<Mutex<()>>,

    //IO utility objects
    pub ureader: UBJsonReader,
    pub json: Json,
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

impl Settings {
    pub fn new() -> Self {
        Settings {
            data_directory: None,
            app_name: "app".into(),
            defaults: ObjectMap::new(),
            values: JHashMap::new(),
            modified: false,
            error_handler: None,
            has_errored: false,
            should_autosave: true,
            loaded: false,
            write_compressed: false,
            load_override: None,
            force_save_override: None,
            last_backup_time: 0,
            executor: None,
            lock: Arc::new(Mutex::new(())),
            ureader: UBJsonReader::new(),
            json: Json::new(),
        }
    }

    pub fn set_json(&mut self, json: Json) {
        self.json = json;
    }

    pub fn set_compressed(&mut self, compressed: bool) {
        self.write_compressed = compressed;
    }

    pub fn get_app_name(&self) -> &str {
        &self.app_name
    }

    pub fn set_app_name(&mut self, name: &str) {
        self.app_name = name.to_string();
    }

    /// Sets the error handler function.
    /// This function gets called when `forceSave` or `load` fails. This can occur most often on browsers,
    /// where extensions can block writing to local storage.
    pub fn set_error_handler(&mut self, handler: impl Fn(&Throwable) + 'static) {
        self.error_handler = Some(Rc::new(handler));
    }

    /// Set whether the data should autosave immediately upon changing a value.
    /// Default value: true.
    pub fn set_autosave(&mut self, autosave: bool) {
        self.should_autosave = autosave;
    }

    pub fn modified(&self) -> bool {
        self.modified
    }

    fn handle_error(&mut self, error: Throwable, payload: Option<Box<dyn std::any::Any + Send>>) {
        if let Some(handler) = self.error_handler.clone() {
            if !self.has_errored {
                handler(&error);
            }
        } else {
            match payload {
                Some(p) => resume_unwind(p),
                None => panic!("{error}"),
            }
        }
        self.has_errored = true;
    }

    /// Loads all values and keybinds.
    pub fn load(&mut self) {
        if let Some(f) = self.load_override {
            return f(self);
        }
        if let Err(payload) = catch_unwind(AssertUnwindSafe(|| self.load_values())) {
            let error = Throwable::from_panic(payload.as_ref());
            Log::err_with("Error loading settings", &error);
            self.handle_error(error, Some(payload));
        }
        //if loading failed, it still counts
        self.loaded = true;
    }

    /// Saves all values and keybinds.
    pub fn force_save(&mut self) {
        if let Some(f) = self.force_save_override {
            return f(self);
        }
        //never loaded, nothing to save
        if !self.loaded {
            return;
        }
        if let Err(payload) = catch_unwind(AssertUnwindSafe(|| self.save_values())) {
            let error = Throwable::from_panic(payload.as_ref());
            Log::err_with("Error writing settings", &error);
            self.handle_error(error, Some(payload));
        }
        self.modified = false;
    }

    /// Manually save, if the settings have been loaded at some point.
    pub fn manual_save(&mut self) {
        if self.loaded {
            self.force_save();
        }
    }

    /// Saves if any modifications were done.
    pub fn autosave(&mut self) {
        if self.modified && self.should_autosave {
            self.force_save();
            self.modified = false;
        }
    }

    /// Loads a settings file into `values` using the specified appName.
    pub fn load_values(&mut self) {
        //don't load settings files if neither of them exist
        if !self.get_settings_file().exists() && !self.get_backup_settings_file().exists() {
            return;
        }

        let result = attempt(|| {
            self.load_values_file(&self.get_settings_file())?;
            //back up the save file, as the values have now been loaded successfully
            self.get_settings_file().copy_to(&self.get_backup_settings_file());
            Ok(())
        });

        if let Err(e) = result {
            Log::err_with("Failed to load base settings file, attempting to load backup.", &e);

            let mut attempts: Seq<Fi> = self.get_backup_folder().seq();
            attempts.add(self.get_backup_settings_file());
            //sort with latest modified file first
            attempts.sort_by(|a, b| crate::rt::java::int_compare(-a.last_modified(), -b.last_modified()));

            for at in attempts.iter() {
                let r = attempt(|| {
                    self.load_values_file(at)?;
                    at.copy_to(&self.get_settings_file());
                    Ok(())
                });
                match r {
                    Ok(()) => {
                        Log::info("Loaded backup settings file successfully!", &[]);
                        //break out of loop, we're done here
                        return;
                    }
                    Err(e3) => Log::err_with("Failed to load backup settings file.", &e3),
                }
            }
        }
    }

    /// `loadValues(Fi file) throws IOException`
    pub fn load_values_file(&mut self, file: &Fi) -> Result<(), Throwable> {
        self.read_values(file).map_err(io_throwable)
    }

    fn read_values(&mut self, file: &Fi) -> io::Result<()> {
        let _guard = self.lock.clone();
        let _guard = _guard.lock().unwrap_or_else(|e| e.into_inner());
        //read the first few bytes to check if it is compressed.
        let mut header = [0u8; 2];
        file.read_bytes_into(&mut header, 0, 2);
        let compressed = header[0] == 0x78 && (header[1] == 0x01 || header[1] == 0x5E || header[1] == 0x9c || header[1] == 0xda);

        let buffered = file.read_buffered(8192);
        let input: Box<dyn Read> = if compressed { Box::new(InflaterInputStream::new(buffered)) } else { Box::new(buffered) };
        let mut stream = DataInputStream::new(input);

        let amount = stream.read_int()?;
        //current theory: when corruptions happen, the only things written to the stream are a bunch of zeroes
        //try to anticipate this case and throw an exception when 0 values are written
        if amount <= 0 {
            return Err(io_exception("0 values are not allowed."));
        }
        for _ in 0..amount {
            let key = stream.read_utf()?;

            let type_ = stream.read_byte()?;

            let value = match type_ {
                TYPE_BOOL => SettingValue::Bool(stream.read_boolean()?),
                TYPE_INT => SettingValue::Int(stream.read_int()?),
                TYPE_LONG => SettingValue::Long(stream.read_long()?),
                TYPE_FLOAT => SettingValue::Float(stream.read_float()?),
                TYPE_STRING => SettingValue::Str(stream.read_utf()?),
                TYPE_BINARY => {
                    let length = stream.read_int()?;
                    if length < 0 {
                        panic!("NegativeArraySizeException: {length}");
                    }
                    let mut bytes = vec![0u8; length as usize];
                    stream.read_fully(&mut bytes)?;
                    SettingValue::Bytes(bytes)
                }
                _ => return Err(io_exception(format!("Unknown key type: {type_}"))),
            };
            self.values.put(key, value);
        }
        //make sure all data was read - this helps with potential corruption
        let end = stream.read_stream_byte()?;
        if end != -1 {
            return Err(io_exception(format!("Trailing settings data; expected EOF, but got: {end}")));
        }
        Ok(())
    }

    /// The bytes of the (uncompressed) settings file for the current values.
    pub fn serialize_values(&self) -> io::Result<Vec<u8>> {
        let mut stream = DataOutputStream::new(Vec::new());
        stream.write_int(self.values.size() as i32)?;

        for (key, value) in self.values.iter() {
            stream.write_utf(key)?;

            match value {
                SettingValue::Bool(b) => {
                    stream.write_byte(TYPE_BOOL as i32)?;
                    stream.write_boolean(*b)?;
                }
                SettingValue::Int(i) => {
                    stream.write_byte(TYPE_INT as i32)?;
                    stream.write_int(*i)?;
                }
                SettingValue::Long(l) => {
                    stream.write_byte(TYPE_LONG as i32)?;
                    stream.write_long(*l)?;
                }
                SettingValue::Float(f) => {
                    stream.write_byte(TYPE_FLOAT as i32)?;
                    stream.write_float(*f)?;
                }
                SettingValue::Str(s) => {
                    stream.write_byte(TYPE_STRING as i32)?;
                    stream.write_utf(s)?;
                }
                SettingValue::Bytes(b) => {
                    stream.write_byte(TYPE_BINARY as i32)?;
                    stream.write_int(b.len() as i32)?;
                    stream.write_bytes(b)?;
                }
            }
        }
        Ok(stream.into_inner())
    }

    /// Saves all entries from `values` into the correct location.
    pub fn save_values(&mut self) {
        let file = self.get_settings_file();

        {
            let lock = self.lock.clone();
            let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let compressed = self.write_compressed;
            let result = attempt(|| {
                let bytes = self.serialize_values().map_err(io_throwable)?;
                let out = file.write_buffered(false, 8192);
                if compressed {
                    let mut d = FastDeflaterOutputStream::new(out);
                    d.write_all(&bytes).and_then(|_| d.close()?.flush()).map_err(io_throwable)?;
                } else {
                    let mut out = out;
                    out.write_all(&bytes).and_then(|_| out.flush()).map_err(io_throwable)?;
                }
                Ok(())
            });
            if let Err(e) = result {
                //file is now corrupt, delete it
                file.delete();
                panic!("RuntimeException: Error writing preferences: {file} ({e})");
            }
        }

        if Time::time_since_millis(self.last_backup_time) > MIN_BACKUP_INTERVAL_MS {
            self.last_backup_time = Time::millis();

            let backup_folder = self.get_backup_folder();
            let lock = self.lock.clone();
            self.submit(Box::new(move || {
                //make sure two backups can't happen at once.
                let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());

                let mut previous: Seq<Fi> = backup_folder.seq();
                //make sure first file is most recent, last is oldest
                previous.sort_by(|a, b| crate::rt::java::int_compare(-a.last_modified(), -b.last_modified()));

                //create new entry in the backup folder
                file.copy_to(&backup_folder.child(&format!("{}.bin", crate::rt::java::current_time_millis())));

                //delete older backups if they exceed the max backup count
                while previous.size() >= MAX_BACKUPS {
                    previous.pop().delete();
                }
            }));
        }
    }

    /// `executor.submit(...)`: exceptions in the task are swallowed (kept in the Future in Java).
    fn submit(&mut self, job: Job) {
        let sender = self.executor.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("Settings Backup".into())
                .spawn(move || {
                    for job in rx {
                        let _ = catch_unwind(AssertUnwindSafe(job));
                    }
                })
                .expect("unable to start the settings backup thread");
            tx
        });
        let _ = sender.send(job);
    }

    /// Waits for the pending backup tasks (no Java equivalent; used by tests and shutdown).
    pub fn wait_for_backups(&self) {
        if let Some(sender) = &self.executor {
            let (tx, rx) = mpsc::channel::<()>();
            if sender.send(Box::new(move || { let _ = tx.send(()); })).is_ok() {
                let _ = rx.recv();
            }
        }
    }

    /// Returns the file used for writing settings to. Not available on all platforms!
    pub fn get_settings_file(&self) -> Fi {
        self.get_data_directory().child("settings.bin")
    }

    pub fn get_backup_folder(&self) -> Fi {
        self.get_data_directory().child("settings_backups")
    }

    pub fn get_backup_settings_file(&self) -> Fi {
        self.get_data_directory().child("settings_backup.bin")
    }

    /// Returns the directory where all settings and data is placed.
    pub fn get_data_directory(&self) -> Fi {
        match &self.data_directory {
            None => Core::files().absolute(&OS::get_app_data_directory_string(&self.app_name)),
            Some(d) => d.clone(),
        }
    }

    /// Sets the settings file where everything is written to.
    pub fn set_data_directory(&mut self, file: Fi) {
        self.data_directory = Some(file);
    }

    /// Set up a list of defaults values.
    /// Format: name1, default1, name2, default2, etc
    pub fn defaults(&mut self, objects: Vec<(&str, SettingValue)>) {
        for (name, value) in objects {
            self.defaults.put(name.to_string(), value);
        }
    }

    /// Clears all preference values.
    pub fn clear(&mut self) {
        self.values.clear();
    }

    pub fn get_default(&self, name: &str) -> Option<&SettingValue> {
        self.defaults.get(&name.to_string())
    }

    pub fn has(&self, name: &str) -> bool {
        self.values.contains_key(&name.to_string())
    }

    /// `get(String name, Object def)`
    pub fn get(&self, name: &str, def: Option<SettingValue>) -> Option<SettingValue> {
        match self.values.get(&name.to_string()) {
            Some(v) => Some(v.clone()),
            None => def,
        }
    }

    pub fn is_modified(&self) -> bool {
        self.modified
    }

    /// `putJson(String name, Object value)`
    pub fn put_json(&mut self, name: &str, value: &Value) {
        self.put_json_typed(name, None, value);
    }

    /// `putJson(String name, Class<?> elementType, Object value)`
    pub fn put_json_typed(&mut self, name: &str, element_type: Option<&'static Class>, value: &Value) {
        let byte_stream = SharedBytes::default();

        self.json.set_writer(Box::new(UBJsonWriter::new(byte_stream.clone())));
        if let Err(e) = self.json.write_value_typed(value, value.get_class(), element_type) {
            e.throw();
        }

        let bytes = byte_stream.0.lock().unwrap().clone();
        self.put(name, SettingValue::Bytes(bytes));

        self.modified = true;
    }

    /// `getJson(String name, Class<T> type, Class elementType, Prov<T> def)`
    pub fn get_json_typed(&mut self, name: &str, type_: Option<&'static Class>, element_type: Option<&'static Class>, def: impl FnOnce() -> Value) -> Value {
        let result = attempt(|| {
            if !self.has(name) {
                return Ok(None);
            }
            let bytes = self.get_bytes(name).unwrap_or_else(|| panic!("NullPointerException"));
            let mut input = BufReader::new(Cursor::new(bytes));
            let data = self.ureader.parse(&mut input).map_err(io_throwable)?;
            self.json.read_value_typed(type_, element_type, Some(&data)).map(Some).map_err(|e| e.to_throwable())
        });
        match result {
            Ok(Some(v)) => v,
            Ok(None) => def(),
            Err(e) => {
                Log::err_with(&format!("Error reading JSON with key '{name}'"), &e);
                def()
            }
        }
    }

    /// `getJson(String name, Class<T> type, Prov<T> def)`
    pub fn get_json(&mut self, name: &str, type_: Option<&'static Class>, def: impl FnOnce() -> Value) -> Value {
        self.get_json_typed(name, type_, None, def)
    }

    /// `getFloat(String name, float def)`
    pub fn get_float_or(&self, name: &str, def: f32) -> f32 {
        self.get(name, Some(SettingValue::Float(def))).unwrap().as_float()
    }

    /// `getLong(String name, long def)`
    pub fn get_long_or(&self, name: &str, def: i64) -> i64 {
        self.get(name, Some(SettingValue::Long(def))).unwrap().as_long()
    }

    /// `getLong(String name)`
    pub fn get_long(&self, name: &str) -> i64 {
        self.get_long_or(name, 0)
    }

    /// `getInt(String name, int def)`
    pub fn get_int_or(&self, name: &str, def: i32) -> i32 {
        self.get(name, Some(SettingValue::Int(def))).unwrap().as_int()
    }

    /// `getBool(String name, boolean def)`: `def` if the stored value is not a boolean.
    pub fn get_bool_or(&self, name: &str, def: bool) -> bool {
        match self.get(name, Some(SettingValue::Bool(def))) {
            Some(SettingValue::Bool(b)) => b,
            _ => def,
        }
    }

    /// `getBytes(String name, byte[] def)`
    pub fn get_bytes_or(&self, name: &str, def: Option<Vec<u8>>) -> Option<Vec<u8>> {
        self.get(name, def.map(SettingValue::Bytes)).map(|v| v.as_bytes().to_vec())
    }

    /// `getString(String name, String def)`
    pub fn get_string_or(&self, name: &str, def: Option<&str>) -> Option<String> {
        self.get(name, def.map(SettingValue::from)).map(|v| v.as_str().to_string())
    }

    /// `getFloat(String name)`: the default is `defaults.get(name, 0f)`.
    pub fn get_float(&self, name: &str) -> f32 {
        let def = self.defaults.get(&name.to_string()).map(|d| d.as_float()).unwrap_or(0.0);
        self.get_float_or(name, def)
    }

    /// `getInt(String name)`: the default is `defaults.get(name, 0)`.
    pub fn get_int(&self, name: &str) -> i32 {
        let def = self.defaults.get(&name.to_string()).map(|d| d.as_int()).unwrap_or(0);
        self.get_int_or(name, def)
    }

    /// `getBool(String name)`: the default is `defaults.get(name, false)`.
    pub fn get_bool(&self, name: &str) -> bool {
        let def = self.defaults.get(&name.to_string()).map(|d| d.as_bool()).unwrap_or(false);
        self.get_bool_or(name, def)
    }

    /// Runs the specified code once, and never again.
    pub fn get_bool_once_run(&mut self, name: &str, run: impl FnOnce()) {
        if !self.get_bool_or(name, false) {
            run();
            self.put(name, true);
        }
    }

    /// Returns true once, and never again.
    pub fn get_bool_once(&mut self, name: &str) -> bool {
        let val = self.get_bool_or(name, false);
        self.put(name, true);
        !val
    }

    /// `getBytes(String name)`: the default is `defaults.get(name)`.
    pub fn get_bytes(&self, name: &str) -> Option<Vec<u8>> {
        let def = self.defaults.get(&name.to_string()).map(|d| d.as_bytes().to_vec());
        self.get_bytes_or(name, def)
    }

    /// `getString(String name)`: the default is `defaults.get(name)`.
    pub fn get_string(&self, name: &str) -> Option<String> {
        let def = self.defaults.get(&name.to_string()).map(|d| d.as_str().to_string());
        self.get_string_or(name, def.as_deref())
    }

    pub fn put_all(&mut self, map: &ObjectMap<String, SettingValue>) {
        for (key, value) in map.entries() {
            self.put(key, value.clone());
        }
    }

    /// Toggles a boolean value.
    pub fn toggle(&mut self, name: &str) {
        let v = !self.get_bool(name);
        self.put(name, v);
    }

    /// JS compatibility method.
    pub fn put_int(&mut self, name: &str, value: i32) {
        self.put(name, value);
    }

    /// JS compatibility method.
    pub fn put_float(&mut self, name: &str, value: f32) {
        self.put(name, value);
    }

    /// Stores an object in the preference map.
    pub fn put(&mut self, name: &str, object: impl Into<SettingValue>) {
        self.values.put(name.to_string(), object.into());
        self.modified = true;
    }

    pub fn remove(&mut self, name: &str) {
        self.values.remove(&name.to_string());
        self.modified = true;
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.values.keys()
    }

    pub fn key_size(&self) -> i32 {
        self.values.size() as i32
    }
}

/// `ByteArrayOutputStream` shared with the `UBJsonWriter` that `Json` owns.
#[derive(Clone, Default)]
struct SharedBytes(Arc<Mutex<Vec<u8>>>);

impl Write for SharedBytes {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

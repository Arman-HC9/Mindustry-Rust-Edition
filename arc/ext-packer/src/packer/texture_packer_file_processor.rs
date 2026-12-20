// port of: Arc-160.8/extensions/packer/src/arc/packer/TexturePackerFileProcessor.java

//! @author Nathan Sweet
//!
//! Port notes: `dirToSettings` (an `ObjectMap` that is only looked up) is a list of pairs. The anonymous
//! `FileProcessor` subclasses are small structs implementing [`FileProcessorT`].

use std::rc::Rc;

use arc_core::rt::java::{parse_int, string_compare_to};
use arc_core::rt::jfile::JFile;
use arc_core::rt::jregex::Pattern;
use arc_core::rt::throwable::{try_catch, Throwable};
use arc_core::util::serialization::json::Json;
use arc_core::util::serialization::json_reader::JsonReader;

use crate::packer::file_processor::{process_files_base, process_root_base, Entry, FileProcessor, FileProcessorT};
use crate::packer::texture_packer::{Settings, TexturePacker};

pub struct TexturePackerFileProcessor {
    pub fp: FileProcessor,
    default_settings: Settings,
    dir_to_settings: Vec<(JFile, Settings)>,
    json: Json,
    pack_file_name: String,
    root: Option<JFile>,
    pub(crate) ignore_dirs: Vec<JFile>,
    pub(crate) count_only: bool,
    pub(crate) pack_count: i32,
}

impl Default for TexturePackerFileProcessor {
    fn default() -> Self {
        Self::new(Settings::default(), "pack.aatls")
    }
}

impl TexturePackerFileProcessor {
    pub fn new(default_settings: Settings, pack_file_name: &str) -> Self {
        let mut pack_file_name = pack_file_name.to_string();
        if pack_file_name.to_lowercase().ends_with(&default_settings.atlas_extension.to_lowercase()) {
            let keep = pack_file_name.encode_utf16().count() - default_settings.atlas_extension.encode_utf16().count();
            pack_file_name = String::from_utf16_lossy(&pack_file_name.encode_utf16().take(keep).collect::<Vec<_>>());
        }

        let mut fp = FileProcessor::new();
        fp.set_flatten_output(true);
        fp.add_input_suffix(&[".png", ".jpg", ".jpeg"]);

        // Sort input files by name to avoid platform-dependent atlas output changes.
        fp.set_comparator(Some(Rc::new(|a: &JFile, b: &JFile| string_compare_to(a.get_name(), b.get_name()))));

        TexturePackerFileProcessor {
            fp,
            default_settings,
            dir_to_settings: Vec::new(),
            json: Json::new(),
            pack_file_name,
            root: None,
            ignore_dirs: Vec::new(),
            count_only: false,
            pack_count: 0,
        }
    }

    fn settings_for(&self, dir: &JFile) -> Option<&Settings> {
        self.dir_to_settings.iter().find(|(d, _)| d == dir).map(|(_, s)| s)
    }

    fn merge(&mut self, settings: &mut Settings, settings_file: &JFile) {
        let result = try_catch(|| -> Result<(), Throwable> {
            let text = std::fs::read_to_string(settings_file.to_path_buf())
                .map_err(|e| Throwable::new("java.io.FileNotFoundException", Some(&format!("{settings_file} ({e})"))))?;
            let data = JsonReader::new().parse(&text);
            settings.read_fields(&mut self.json, &data)
        });
        let ex = match result {
            Ok(Ok(())) => return,
            Ok(Err(ex)) | Err(ex) => ex,
        };
        panic!("ArcRuntimeException: Error reading settings file: {settings_file}: {}", ex.stack_trace_string());
    }

    fn delete_output(&mut self, output_root: &JFile) -> Result<(), Throwable> {
        let root = self.root.clone().unwrap_or_else(|| panic!("NullPointerException: root is null"));
        // Load root settings to get scale.
        let settings_file = JFile::with_parent(&root, "pack.json");
        let mut root_settings = self.default_settings.clone();
        if settings_file.exists() {
            root_settings = root_settings.copy();
            self.merge(&mut root_settings, &settings_file);
        }

        let atlas_extension = Pattern::quote(&root_settings.atlas_extension);

        for i in 0..root_settings.scale.len() {
            let mut delete_processor = DeleteProcessor { fp: FileProcessor::new() };
            delete_processor.fp.set_recursive(false);

            let pack_file = JFile::new(&root_settings.get_scaled_pack_file_name(&self.pack_file_name, i));

            let mut prefix = pack_file.get_name().to_string();
            if let Some(dot_index) = prefix.rfind('.') {
                prefix.truncate(dot_index);
            }
            delete_processor.fp.add_input_regex(&[&format!("(?i){prefix}\\d*\\.(png|jpg|jpeg)")]);
            delete_processor.fp.add_input_regex(&[&format!("(?i){prefix}{atlas_extension}")]);

            match pack_file.get_parent() {
                None => {
                    delete_processor.process_root(output_root, None)?;
                }
                Some(dir) => {
                    let path = format!("{output_root}/{dir}");
                    if JFile::new(&path).exists() {
                        delete_processor.process_str(&path, None)?;
                    }
                }
            }
        }
        Ok(())
    }
}

impl FileProcessorT for TexturePackerFileProcessor {
    fn fp(&mut self) -> &mut FileProcessor {
        &mut self.fp
    }

    fn process_root(&mut self, input_file: &JFile, output_root: Option<&JFile>) -> Result<Vec<Entry>, Throwable> {
        self.root = Some(input_file.clone());

        // Collect pack.json setting files.
        let mut settings_processor = SettingsCollector { fp: FileProcessor::new(), files: Vec::new() };
        settings_processor.fp.add_input_regex(&["pack\\.json"]);
        settings_processor.process_root(input_file, None)?;
        let mut settings_files = settings_processor.files;
        // Sort parent first.
        settings_files.sort_by_key(|file| file.to_string().encode_utf16().count());
        let root = input_file.clone();
        for settings_file in &settings_files {
            // Find first parent with settings, or use defaults.
            let mut settings: Option<Settings> = None;
            let mut parent = settings_file.get_parent_file();
            while let Some(p) = parent {
                if p == root {
                    break;
                }
                parent = p.get_parent_file();
                if let Some(s) = parent.as_ref().and_then(|p| self.settings_for(p)) {
                    settings = Some(s.copy());
                    break;
                }
            }
            let mut settings = settings.unwrap_or_else(|| self.default_settings.copy());
            // Merge settings from current directory.
            self.merge(&mut settings, settings_file);
            let dir = settings_file.get_parent_file().unwrap_or_else(|| panic!("NullPointerException"));
            match self.dir_to_settings.iter_mut().find(|(d, _)| *d == dir) {
                Some(entry) => entry.1 = settings,
                None => self.dir_to_settings.push((dir, settings)),
            }
        }

        // Count the number of texture packer invocations.
        self.count_only = true;
        process_root_base(self, input_file, output_root)?;
        self.count_only = false;

        // Do actual processing.
        process_root_base(self, input_file, output_root)
    }

    fn process_files(&mut self, files: &[JFile], output_root: Option<&JFile>) -> Result<Vec<Entry>, Throwable> {
        // Delete pack file and images.
        if self.count_only {
            let output_root = output_root.unwrap_or_else(|| panic!("NullPointerException: outputRoot is null"));
            if output_root.exists() {
                self.delete_output(output_root)?;
            }
        }
        process_files_base(self, files, output_root)
    }

    fn process_dir(&mut self, input_dir: &Entry, files: &mut Vec<Entry>) -> Result<(), Throwable> {
        if self.ignore_dirs.contains(&input_dir.input_file) {
            return Ok(());
        }

        // Find first parent with settings, or use defaults.
        let mut settings: Option<Settings>;
        let mut parent = Some(input_dir.input_file.clone());
        loop {
            settings = parent.as_ref().and_then(|p| self.settings_for(p)).cloned();
            if settings.is_some() {
                break;
            }
            match &parent {
                None => break,
                Some(p) if Some(p) == self.root.as_ref() => break,
                Some(p) => parent = p.get_parent_file(),
            }
        }
        let settings = settings.unwrap_or_else(|| self.default_settings.clone());

        if settings.ignore {
            return Ok(());
        }

        let mut files_owned;
        let files: &mut Vec<Entry> = if settings.combine_subdirectories {
            // Collect all files under subdirectories and ignore subdirectories without pack.json files.
            let mut collector = CombineCollector {
                fp: FileProcessor::copy_of(&self.fp),
                input_dir: input_dir.input_file.clone(),
                count_only: self.count_only,
                ignore_dirs: &mut self.ignore_dirs,
            };
            files_owned = collector.process_root(&input_dir.input_file, None)?;
            &mut files_owned
        } else {
            files
        };

        if files.is_empty() {
            return Ok(());
        }

        if self.count_only {
            self.pack_count += 1;
            return Ok(());
        }

        let digit_suffix = Pattern::compile("(.*?)(\\d+)$");

        // Sort by name using numeric suffix, then alpha.
        files.sort_by(|entry1, entry2| {
            let strip = |e: &Entry| {
                let full = e.input_file.get_name();
                match full.rfind('.') {
                    Some(dot_index) => full[..dot_index].to_string(),
                    None => full.to_string(),
                }
            };
            let full1 = strip(entry1);
            let full2 = strip(entry2);

            let mut name1 = full1.clone();
            let mut name2 = full2.clone();
            let mut num1 = 0;
            let mut num2 = 0;

            let mut matcher = digit_suffix.matcher(&full1);
            if matcher.matches() {
                if let Ok(n) = parse_int(matcher.group(2).unwrap(), 10) {
                    num1 = n;
                    name1 = matcher.group(1).unwrap().to_string();
                }
            }
            let mut matcher = digit_suffix.matcher(&full2);
            if matcher.matches() {
                if let Ok(n) = parse_int(matcher.group(2).unwrap(), 10) {
                    num2 = n;
                    name2 = matcher.group(1).unwrap().to_string();
                }
            }
            let compare = string_compare_to(&name1, &name2);
            if compare != 0 || num1 == num2 {
                return compare.cmp(&0);
            }
            num1.wrapping_sub(num2).cmp(&0)
        });

        // Pack.
        if !settings.silent {
            match input_dir.input_file.get_canonical_path() {
                Ok(p) => println!("{p}"),
                Err(_) => println!("{}", input_dir.input_file.get_absolute_path()),
            }
        }

        let mut packer = TexturePacker::new(self.root.as_ref(), settings);
        for file in files.iter() {
            packer.add_image_file(file.input_file.clone());
        }

        //this part can be multithreaded
        packer.pack(input_dir.output_dir.as_ref().unwrap_or_else(|| panic!("NullPointerException: outputDir is null")), &self.pack_file_name);
        Ok(())
    }
}

/// The anonymous processor collecting `pack.json` files.
struct SettingsCollector {
    fp: FileProcessor,
    files: Vec<JFile>,
}

impl FileProcessorT for SettingsCollector {
    fn fp(&mut self) -> &mut FileProcessor {
        &mut self.fp
    }

    fn process_file(&mut self, input_file: &Entry) -> Result<(), Throwable> {
        self.files.push(input_file.input_file.clone());
        Ok(())
    }
}

/// The anonymous processor deleting a previous output.
struct DeleteProcessor {
    fp: FileProcessor,
}

impl FileProcessorT for DeleteProcessor {
    fn fp(&mut self) -> &mut FileProcessor {
        &mut self.fp
    }

    fn process_file(&mut self, input_file: &Entry) -> Result<(), Throwable> {
        input_file.input_file.delete();
        Ok(())
    }
}

/// The anonymous processor of `combineSubdirectories`.
struct CombineCollector<'a> {
    fp: FileProcessor,
    input_dir: JFile,
    count_only: bool,
    ignore_dirs: &'a mut Vec<JFile>,
}

impl FileProcessorT for CombineCollector<'_> {
    fn fp(&mut self) -> &mut FileProcessor {
        &mut self.fp
    }

    fn process_dir(&mut self, entry_dir: &Entry, files: &mut Vec<Entry>) -> Result<(), Throwable> {
        if entry_dir.input_file != self.input_dir && JFile::with_parent(&entry_dir.input_file, "pack.json").exists() {
            files.clear();
            return Ok(());
        }
        if !self.count_only {
            self.ignore_dirs.push(entry_dir.input_file.clone());
        }
        Ok(())
    }

    fn process_file(&mut self, entry: &Entry) -> Result<(), Throwable> {
        self.add_processed_file(entry.clone());
        Ok(())
    }
}

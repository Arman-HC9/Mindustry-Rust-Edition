// port of: Arc-160.8/extensions/packer/src/arc/packer/FileProcessor.java

//! Collects files recursively, filtering by file name. Callbacks are provided to process files and the results are
//! collected, either `processFile(Entry)` or `processDir(Entry, Seq)` can be overridden, or both. The entries provided to
//! the callbacks have the original file, the output directory, and the output file. If `setFlattenOutput(boolean)` is
//! false, the output will match the directory structure of the input.
//! @author Nathan Sweet
//!
//! Port notes: the overridable methods (including both `process` overloads, which subclasses override and which call each
//! other virtually) are the trait [`FileProcessorT`]; their Java bodies are the `*_base` functions, called by an override
//! as `super.m(…)`. A plain [`FileProcessor`] implements the trait with the defaults. Java's `throws Exception` is
//! `Result<_, Throwable>`. The `LinkedHashMap<File, Seq<Entry>>` is an insertion-ordered list (keys may be null).

use std::rc::Rc;

use arc_core::rt::jfile::JFile;
use arc_core::rt::jregex::{self, Pattern};
use arc_core::rt::throwable::Throwable;

/// `java.io.FilenameFilter.accept(File dir, String name)`
pub type FilenameFilter = Rc<dyn Fn(Option<&JFile>, &str) -> bool>;
/// `Comparator<File>`
pub type FileComparator = Rc<dyn Fn(&JFile, &JFile) -> i32>;

/// The state of a `FileProcessor`.
#[derive(Clone)]
pub struct FileProcessor {
    pub(crate) input_filter: Option<FilenameFilter>,
    pub(crate) comparator: Option<FileComparator>,
    pub(crate) input_regex: Vec<Pattern>,
    pub(crate) output_suffix: Option<String>,
    pub(crate) output_files: Vec<Entry>,
    pub(crate) recursive: bool,
    pub(crate) flatten_output: bool,
}

impl Default for FileProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProcessor {
    pub fn new() -> Self {
        FileProcessor {
            input_filter: None,
            comparator: Some(Rc::new(|a: &JFile, b: &JFile| arc_core::rt::java::string_compare_to(a.get_name(), b.get_name()))),
            input_regex: Vec::new(),
            output_suffix: None,
            output_files: Vec::new(),
            recursive: true,
            flatten_output: false,
        }
    }

    /// Copy constructor. (`FileProcessor(FileProcessor processor)`: the configuration, not the processed files)
    pub fn copy_of(processor: &FileProcessor) -> Self {
        FileProcessor { output_files: Vec::new(), ..processor.clone() }
    }

    pub fn set_input_filter(&mut self, input_filter: Option<FilenameFilter>) -> &mut Self {
        self.input_filter = input_filter;
        self
    }

    /// Sets the comparator for `processDir(Entry, Seq)`. By default the files are sorted by alpha.
    pub fn set_comparator(&mut self, comparator: Option<FileComparator>) -> &mut Self {
        self.comparator = comparator;
        self
    }

    /// Adds a case insensitive suffix for matching input files.
    pub fn add_input_suffix(&mut self, suffixes: &[&str]) -> &mut Self {
        for suffix in suffixes {
            self.add_input_regex(&[&format!("(?i).*{}", Pattern::quote(suffix))]);
        }
        self
    }

    pub fn add_input_regex(&mut self, regexes: &[&str]) -> &mut Self {
        for regex in regexes {
            self.input_regex.push(Pattern::compile(regex));
        }
        self
    }

    /// Sets the suffix for output files, replacing the extension of the input file.
    pub fn set_output_suffix(&mut self, output_suffix: Option<&str>) -> &mut Self {
        self.output_suffix = output_suffix.map(str::to_string);
        self
    }

    pub fn set_flatten_output(&mut self, flatten_output: bool) -> &mut Self {
        self.flatten_output = flatten_output;
        self
    }

    /// Default is true.
    pub fn set_recursive(&mut self, recursive: bool) -> &mut Self {
        self.recursive = recursive;
        self
    }

    fn entry_compare(&self, o1: &Entry, o2: &Entry) -> i32 {
        (self.comparator.as_ref().unwrap())(&o1.input_file, &o2.input_file)
    }

    fn process_tree(&self, files: &[JFile], output_root: &JFile, output_dir: &JFile, dir_to_entries: &mut DirEntries, depth: i32) {
        // Store empty entries for every directory.
        for file in files {
            let dir = file.get_parent_file();
            if !dir_to_entries.iter().any(|(d, _)| *d == dir) {
                dir_to_entries.push((dir, Vec::new()));
            }
        }

        for file in files {
            if file.is_file() {
                if !self.input_regex.is_empty() {
                    let found = self.input_regex.iter().any(|pattern| pattern.matcher(file.get_name()).matches());
                    if !found {
                        continue;
                    }
                }

                let dir = file.get_parent_file();
                if let Some(filter) = &self.input_filter {
                    if !filter(dir.as_ref(), file.get_name()) {
                        continue;
                    }
                }

                let mut output_name = file.get_name().to_string();
                if let Some(suffix) = &self.output_suffix {
                    output_name = jregex::replace_all(&output_name, "(.*)\\..*", "$1") + suffix;
                }

                let output_file =
                    if self.flatten_output { JFile::with_parent(output_root, &output_name) } else { JFile::with_parent(output_dir, &output_name) };
                let entry = Entry { depth, input_file: file.clone(), output_dir: Some(output_dir.clone()), output_file: Some(output_file) };

                dir_to_entries.iter_mut().find(|(d, _)| *d == dir).unwrap().1.push(entry);
            }
            if self.recursive && file.is_directory() {
                let subdir =
                    if output_dir.get_path().is_empty() { JFile::new(file.get_name()) } else { JFile::with_parent(output_dir, file.get_name()) };
                let children: Vec<JFile> = file
                    .list_files()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|c| self.input_filter.as_ref().is_none_or(|f| f(Some(file), c.get_name())))
                    .collect();
                self.process_tree(&children, output_root, &subdir, dir_to_entries, depth + 1);
            }
        }
    }
}

type DirEntries = Vec<(Option<JFile>, Vec<Entry>)>;

/// The overridable methods of `FileProcessor`.
pub trait FileProcessorT {
    fn fp(&mut self) -> &mut FileProcessor;

    /// Called with each input file.
    fn process_file(&mut self, _entry: &Entry) -> Result<(), Throwable> {
        Ok(())
    }

    /// Called for each input directory. The files will be `setComparator(Comparator) sorted`. The specified files list
    /// can be modified to change which files are processed.
    fn process_dir(&mut self, _entry_dir: &Entry, _files: &mut Vec<Entry>) -> Result<(), Throwable> {
        Ok(())
    }

    /// Processes the specified input file or directory. (`process(File inputFileOrDir, File outputRoot)`)
    /// @param outputRoot May be null if there is no output from processing the files.
    /// @return the processed files added with `addProcessedFile(Entry)`.
    fn process_root(&mut self, input_file_or_dir: &JFile, output_root: Option<&JFile>) -> Result<Vec<Entry>, Throwable> {
        process_root_base(self, input_file_or_dir, output_root)
    }

    /// Processes the specified input files. (`process(File[] files, File outputRoot)`)
    /// @param outputRoot May be null if there is no output from processing the files.
    /// @return the processed files added with `addProcessedFile(Entry)`.
    fn process_files(&mut self, files: &[JFile], output_root: Option<&JFile>) -> Result<Vec<Entry>, Throwable> {
        process_files_base(self, files, output_root)
    }

    /// `process(String inputFileOrDir, String outputRoot)`
    /// @param outputRoot May be null.
    fn process_str(&mut self, input_file_or_dir: &str, output_root: Option<&str>) -> Result<Vec<Entry>, Throwable> {
        let output = output_root.map(JFile::new);
        self.process_root(&JFile::new(input_file_or_dir), output.as_ref())
    }

    /// This method should be called by `processFile(Entry)` or `processDir(Entry, Seq)` if the return value of
    /// `process(File, File)` or `process(File[], File)` should return all the processed files.
    fn add_processed_file(&mut self, entry: Entry) {
        self.fp().output_files.push(entry);
    }
}

impl FileProcessorT for FileProcessor {
    fn fp(&mut self) -> &mut FileProcessor {
        self
    }
}

/// The Java body of `process(File inputFileOrDir, File outputRoot)`.
pub fn process_root_base<T: FileProcessorT + ?Sized>(
    this: &mut T,
    input_file_or_dir: &JFile,
    output_root: Option<&JFile>,
) -> Result<Vec<Entry>, Throwable> {
    if !input_file_or_dir.exists() {
        panic!("IllegalArgumentException: Input file does not exist: {}", input_file_or_dir.get_absolute_path());
    }
    if input_file_or_dir.is_file() {
        this.process_files(std::slice::from_ref(input_file_or_dir), output_root)
    } else {
        let files = input_file_or_dir.list_files().unwrap_or_else(|| panic!("NullPointerException: listFiles() is null"));
        this.process_files(&files, output_root)
    }
}

fn wrap(message: String, cause: Throwable) -> Throwable {
    Throwable::new("java.lang.Exception", Some(&message)).with_cause(cause)
}

/// The Java body of `process(File[] files, File outputRoot)`.
pub fn process_files_base<T: FileProcessorT + ?Sized>(this: &mut T, files: &[JFile], output_root: Option<&JFile>) -> Result<Vec<Entry>, Throwable> {
    let output_root = output_root.cloned().unwrap_or_else(|| JFile::new(""));
    this.fp().output_files.clear();

    let mut dir_to_entries: DirEntries = Vec::new();
    this.fp().process_tree(files, &output_root, &output_root, &mut dir_to_entries, 0);

    let mut all_entries: Vec<Entry> = Vec::new();
    for (input_dir, mut dir_entries) in dir_to_entries {
        let fp = this.fp().clone();
        if fp.comparator.is_some() {
            dir_entries.sort_by(|a, b| fp.entry_compare(a, b).cmp(&0));
        }

        let input_dir = input_dir.unwrap_or_else(|| panic!("NullPointerException: directory is null"));
        let new_output_dir = if fp.flatten_output {
            Some(output_root.clone())
        } else if !dir_entries.is_empty() {
            dir_entries[0].output_dir.clone()
        } else {
            None
        };
        let mut output_name = input_dir.get_name().to_string();
        if let Some(suffix) = &fp.output_suffix {
            output_name = jregex::replace_all(&output_name, "(.*)\\..*", "$1") + suffix;
        }

        let output_file = new_output_dir
            .as_ref()
            .map(|d| if d.length() == 0 { JFile::new(&output_name) } else { JFile::with_parent(d, &output_name) });
        let entry = Entry { input_file: input_dir.clone(), output_dir: new_output_dir, output_file, depth: 0 };

        if let Err(ex) = this.process_dir(&entry, &mut dir_entries) {
            return Err(wrap(format!("Error processing directory: {}", entry.input_file.get_absolute_path()), ex));
        }
        all_entries.extend(dir_entries);
    }

    let fp = this.fp().clone();
    if fp.comparator.is_some() {
        all_entries.sort_by(|a, b| fp.entry_compare(a, b).cmp(&0));
    }
    for entry in &all_entries {
        if let Err(ex) = this.process_file(entry) {
            return Err(wrap(format!("Error processing file: {}", entry.input_file.get_absolute_path()), ex));
        }
    }

    Ok(this.fp().output_files.clone())
}

/// @author Nathan Sweet
#[derive(Clone, Debug)]
pub struct Entry {
    pub input_file: JFile,
    /// May be null.
    pub output_dir: Option<JFile>,
    pub output_file: Option<JFile>,
    pub depth: i32,
}

impl Entry {
    /// `Entry(File inputFile, File outputFile)`
    pub fn new(input_file: JFile, output_file: Option<JFile>) -> Self {
        Entry { input_file, output_dir: None, output_file, depth: 0 }
    }
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.input_file)
    }
}

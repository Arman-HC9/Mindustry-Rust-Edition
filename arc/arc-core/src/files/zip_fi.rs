// port of: Arc-160.8/arc-core/src/arc/files/ZipFi.java

//! A FileHandle meant for easily representing and reading the contents of a zip/jar file.
//!
//! Port notes: every `ZipFi` of one archive shares a [`ZipTree`] (the Java `allFiles`/`allDirectories` lists
//! and the `ZipFile`); a node is an index into it, and the Java identity comparisons (`dir != file`,
//! `f.parent == this`) compare indices. `new ZipFi(Fi)` is [`ZipFi::new`], which returns the root as a [`Fi`].

use std::io::Read;
use std::sync::{Arc, OnceLock};

use crate::files::fi::{Fi, FiImpl};
use crate::files_class::FileType;
use crate::rt::jfile::JFile;
use crate::rt::zip_file::{ZipEntry, ZipFile};
use crate::struct_::object_map::ObjectMap;
use crate::struct_::object_set::ObjectSet;
use crate::util::log::Log;

/// The state shared by all the handles of one zip file.
pub struct ZipTree {
    zip: ZipFile,
    /// `allFiles`
    nodes: Vec<ZipNode>,
    /// `allDirectories` (indices into `nodes`)
    directories: Vec<usize>,
}

struct ZipNode {
    file: JFile,
    path: String,
    entry: Option<ZipEntry>,
    children: OnceLock<Vec<usize>>,
    parent: OnceLock<Option<usize>>,
}

impl ZipNode {
    fn is_directory(&self) -> bool {
        match &self.entry {
            None => true,
            Some(e) => e.is_directory(),
        }
    }
}

/// `ZipFi`: the overrides of one node.
pub struct ZipFi {
    tree: Arc<ZipTree>,
    index: usize,
}

/// `"..."` without the first `skip` bytes and the following char (`substring(1 + dir.path().length())`).
fn after(path: &str, skip: usize) -> &str {
    let rest = &path[skip..];
    let mut chars = rest.chars();
    if chars.next().is_none() {
        panic!("StringIndexOutOfBoundsException: begin {}, end {}, length {}", skip + 1, path.len(), path.len());
    }
    chars.as_str()
}

fn count_slashes(s: &str) -> i32 {
    s.chars().filter(|&c| c == '/').count() as i32
}

/// `"..."` → `String.lastIndexOf('/')` on a UTF-8 string (byte index of an ASCII char).
fn last_slash(s: &str) -> Option<usize> {
    s.rfind('/')
}

impl ZipFi {
    /// `new ZipFi(Fi zipFileLoc)`: opens the archive and returns its root.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(zip_file_loc: &Fi) -> Fi {
        let zip = match ZipFile::open(zip_file_loc.file().to_path_buf()) {
            Ok(z) => z,
            Err(e) => panic!("ArcRuntimeException: java.io.IOException: {e}"),
        };
        let mut root_file = JFile::new("");

        let entries: Vec<ZipEntry> = zip.entries().to_vec();
        let mut by_name: ObjectMap<String, ZipEntry> = ObjectMap::new();
        for e in &entries {
            by_name.put(e.get_name().to_string(), e.clone());
        }

        let names: Vec<String> = entries.iter().map(|z| z.get_name().replace('\\', "/")).collect();
        let mut paths: ObjectSet<String> = ObjectSet::new();

        for name in names {
            let mut path = name;
            paths.add(path.clone());
            while path.contains('/') && path != "/" && path[..path.len() - 1].contains('/') {
                let index = if path.ends_with('/') { last_slash(&path[..path.len() - 1]).unwrap() } else { last_slash(&path).unwrap() };
                path = path[..index].to_string();
                paths.add(if path.ends_with('/') { path.clone() } else { format!("{path}/") });
            }
        }

        if paths.contains(&"/".to_string()) {
            root_file = JFile::new("/");
            paths.remove(&"/".to_string());
        }

        let mut nodes = Vec::new();
        let mut directories = Vec::new();

        for s in paths.iter() {
            let node = match by_name.get(s) {
                Some(entry) => ZipNode {
                    file: JFile::new(entry.get_name()),
                    path: entry.get_name().replace('\\', "/"),
                    entry: Some(entry.clone()),
                    children: OnceLock::new(),
                    parent: OnceLock::new(),
                },
                None => ZipNode {
                    file: JFile::new(s),
                    path: s.replace('\\', "/"),
                    entry: None,
                    children: OnceLock::new(),
                    parent: OnceLock::new(),
                },
            };
            let dir = node.is_directory();
            nodes.push(node);
            if dir {
                directories.push(nodes.len() - 1);
            }
        }

        // the root: `allFiles.add(this); allDirectories.add(this); parent = null;`
        let parent = OnceLock::new();
        let _ = parent.set(None);
        nodes.push(ZipNode { file: root_file, path: String::new(), entry: None, children: OnceLock::new(), parent });
        let root = nodes.len() - 1;
        directories.push(root);

        let tree = Arc::new(ZipTree { zip, nodes, directories });
        Self::handle(&tree, root)
    }

    fn handle(tree: &Arc<ZipTree>, index: usize) -> Fi {
        Fi::with_impl(tree.nodes[index].file.clone(), FileType::absolute, Arc::new(ZipFi { tree: tree.clone(), index }))
    }

    fn node(&self) -> &ZipNode {
        &self.tree.nodes[self.index]
    }

    fn is_child(tree: &ZipTree, file: usize, dir: usize) -> bool {
        let fp = &tree.nodes[file].path;
        let dp = &tree.nodes[dir].path;
        dir != file
            && fp.starts_with(dp.as_str())
            && (!after(fp, dp.len()).contains('/') || //do not allow extra slashes in the path
            (fp.ends_with('/') && count_slashes(after(fp, dp.len())) == 1))
    }

    fn parent_index(&self) -> Option<usize> {
        //root
        if self.node().path.is_empty() {
            return None;
        }
        *self.node().parent.get_or_init(|| self.tree.directories.iter().copied().find(|&other| Self::is_child(&self.tree, self.index, other)))
    }

    fn children(&self) -> &Vec<usize> {
        self.node().children.get_or_init(|| {
            (0..self.tree.nodes.len())
                .filter(|&f| self.tree.nodes[f].parent.get().copied().flatten() == Some(self.index) || Self::is_child(&self.tree, f, self.index))
                .collect()
        })
    }
}

impl FiImpl for ZipFi {
    fn is_zip(&self) -> bool {
        true
    }

    fn delete(&self, _fi: &Fi) -> bool {
        match self.tree.zip.close() {
            Ok(()) => true,
            Err(e) => {
                Log::err_throwable(&e.into());
                false
            }
        }
    }

    fn exists(&self, _fi: &Fi) -> bool {
        true
    }

    fn child(&self, fi: &Fi, name: &str) -> Fi {
        //trigger cache
        for &child in self.children() {
            if self.tree.nodes[child].file.get_name() == name {
                return Self::handle(&self.tree, child);
            }
        }
        Fi::with_impl(JFile::with_parent(&fi.file, name), FileType::absolute, Arc::new(MissingFi))
    }

    fn name(&self, fi: &Fi) -> String {
        fi.file.get_name().to_string()
    }

    fn path(&self, _fi: &Fi) -> String {
        self.node().path.clone()
    }

    fn parent(&self, _fi: &Fi) -> Option<Fi> {
        self.parent_index().map(|p| Self::handle(&self.tree, p))
    }

    fn list(&self, _fi: &Fi) -> Vec<Fi> {
        self.children().iter().map(|&c| Self::handle(&self.tree, c)).collect()
    }

    fn is_directory(&self, _fi: &Fi) -> bool {
        self.node().is_directory()
    }

    fn read(&self, _fi: &Fi) -> Box<dyn Read + Send> {
        let Some(entry) = &self.node().entry else { panic!("RuntimeException: Not permitted.") };
        match self.tree.zip.get_input_stream(entry) {
            Ok(r) => r,
            Err(e) => panic!("RuntimeException: java.io.IOException: {e}"),
        }
    }

    fn length(&self, _fi: &Fi) -> i64 {
        match &self.node().entry {
            Some(e) if !self.node().is_directory() => e.get_size(),
            _ => 0,
        }
    }

    fn to_string(&self, _fi: &Fi) -> String {
        self.node().path.clone()
    }
}

/// The anonymous `Fi` returned by `ZipFi.child` for a missing name: `exists()` is false.
struct MissingFi;

impl FiImpl for MissingFi {
    fn exists(&self, _fi: &Fi) -> bool {
        false
    }
}

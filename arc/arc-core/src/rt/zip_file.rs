//! `java.util.zip.ZipFile` / `ZipEntry` (read-only): the central directory is parsed on open and
//! entries keep its order, like `ZipFile.entries()`. Supports stored and deflated entries and
//! ZIP64 sizes/offsets. Entry names are decoded as UTF-8 (Java's default charset for `ZipFile`).

use std::fs::File;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use super::zip::{Inflater, InflaterInputStream};

const STORED: i32 = 0;
const DEFLATED: i32 = 8;

/// `java.util.zip.ZipEntry`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipEntry {
    name: String,
    size: i64,
    compressed_size: i64,
    method: i32,
    crc: i64,
    /// DOS date/time of the entry (`ZipEntry.xdostime` low bits).
    dos_time: i64,
    local_header_offset: u64,
}

impl ZipEntry {
    /// `getName()`
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// `getSize()`: uncompressed size, -1 if unknown.
    pub fn get_size(&self) -> i64 {
        self.size
    }

    /// `getCompressedSize()`
    pub fn get_compressed_size(&self) -> i64 {
        self.compressed_size
    }

    /// `getMethod()`
    pub fn get_method(&self) -> i32 {
        self.method
    }

    /// `getCrc()`
    pub fn get_crc(&self) -> i64 {
        self.crc
    }

    /// Raw MS-DOS date/time field.
    pub fn get_dos_time(&self) -> i64 {
        self.dos_time
    }

    /// `isDirectory()`
    pub fn is_directory(&self) -> bool {
        self.name.ends_with('/')
    }
}

impl std::fmt::Display for ZipEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// `java.util.zip.ZipFile`
#[derive(Debug)]
pub struct ZipFile {
    path: PathBuf,
    entries: Vec<ZipEntry>,
}

fn u16_at(b: &[u8], i: usize) -> u64 {
    u16::from_le_bytes([b[i], b[i + 1]]) as u64
}

fn u32_at(b: &[u8], i: usize) -> u64 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as u64
}

fn u64_at(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap())
}

fn zip_err(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("ZipException: {msg}"))
}

impl ZipFile {
    /// `new ZipFile(File file)`
    pub fn open(path: impl AsRef<Path>) -> io::Result<ZipFile> {
        let path = path.as_ref().to_path_buf();
        let mut f = File::open(&path)?;
        let len = f.metadata()?.len();
        // find the end of central directory record (max comment length 65535)
        let tail_len = len.min(22 + 65535);
        f.seek(SeekFrom::Start(len - tail_len))?;
        let mut tail = vec![0u8; tail_len as usize];
        f.read_exact(&mut tail)?;
        let mut eocd = None;
        if tail.len() >= 22 {
            for i in (0..=tail.len() - 22).rev() {
                if u32_at(&tail, i) == 0x06054b50 {
                    eocd = Some(i);
                    break;
                }
            }
        }
        let eocd = eocd.ok_or_else(|| zip_err("zip END header not found"))?;
        let mut total = u16_at(&tail, eocd + 10);
        let mut cd_size = u32_at(&tail, eocd + 12);
        let mut cd_offset = u32_at(&tail, eocd + 16);
        // ZIP64 end of central directory locator, just before the EOCD
        if eocd >= 20 && u32_at(&tail, eocd - 20) == 0x07064b50 {
            let z64_offset = u64_at(&tail, eocd - 20 + 8);
            f.seek(SeekFrom::Start(z64_offset))?;
            let mut rec = [0u8; 56];
            f.read_exact(&mut rec)?;
            if u32_at(&rec, 0) == 0x06064b50 {
                total = u64_at(&rec, 32);
                cd_size = u64_at(&rec, 40);
                cd_offset = u64_at(&rec, 48);
            }
        }
        f.seek(SeekFrom::Start(cd_offset))?;
        let mut cd = vec![0u8; cd_size as usize];
        f.read_exact(&mut cd)?;
        let mut entries = Vec::with_capacity(total as usize);
        let mut p = 0usize;
        while p + 46 <= cd.len() && u32_at(&cd, p) == 0x02014b50 {
            let method = u16_at(&cd, p + 10) as i32;
            let dos_time = u32_at(&cd, p + 12) as i64;
            let crc = u32_at(&cd, p + 16) as i64;
            let mut csize = u32_at(&cd, p + 20);
            let mut size = u32_at(&cd, p + 24);
            let name_len = u16_at(&cd, p + 28) as usize;
            let extra_len = u16_at(&cd, p + 30) as usize;
            let comment_len = u16_at(&cd, p + 32) as usize;
            let mut offset = u32_at(&cd, p + 42);
            let name_end = p + 46 + name_len;
            if name_end + extra_len > cd.len() {
                return Err(zip_err("invalid CEN header (bad entry name)"));
            }
            let name = String::from_utf8_lossy(&cd[p + 46..name_end]).into_owned();
            // ZIP64 extended information
            let extra = &cd[name_end..name_end + extra_len];
            let mut e = 0;
            while e + 4 <= extra.len() {
                let id = u16_at(extra, e);
                let sz = u16_at(extra, e + 2) as usize;
                if id == 1 {
                    let mut q = e + 4;
                    let end = (e + 4 + sz).min(extra.len());
                    if size == 0xFFFF_FFFF && q + 8 <= end {
                        size = u64_at(extra, q);
                        q += 8;
                    }
                    if csize == 0xFFFF_FFFF && q + 8 <= end {
                        csize = u64_at(extra, q);
                        q += 8;
                    }
                    if offset == 0xFFFF_FFFF && q + 8 <= end {
                        offset = u64_at(extra, q);
                    }
                }
                e += 4 + sz;
            }
            entries.push(ZipEntry {
                name,
                size: size as i64,
                compressed_size: csize as i64,
                method,
                crc,
                dos_time,
                local_header_offset: offset,
            });
            p = name_end + extra_len + comment_len;
        }
        Ok(ZipFile { path, entries })
    }

    /// `getName()`: path of the zip file.
    pub fn get_name(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    /// `entries()`, in central directory order.
    pub fn entries(&self) -> &[ZipEntry] {
        &self.entries
    }

    /// `size()`
    pub fn size(&self) -> i32 {
        self.entries.len() as i32
    }

    /// `getEntry(String name)`; like Java, `"dir"` also finds `"dir/"`.
    pub fn get_entry(&self, name: &str) -> Option<&ZipEntry> {
        self.entries
            .iter()
            .find(|e| e.name == name)
            .or_else(|| self.entries.iter().find(|e| e.name.len() == name.len() + 1 && e.name.starts_with(name) && e.name.ends_with('/')))
    }

    /// `getInputStream(ZipEntry)`: the entry's uncompressed bytes.
    pub fn get_input_stream(&self, entry: &ZipEntry) -> io::Result<Box<dyn Read + Send>> {
        let mut f = File::open(&self.path)?;
        f.seek(SeekFrom::Start(entry.local_header_offset))?;
        let mut header = [0u8; 30];
        f.read_exact(&mut header)?;
        if u32_at(&header, 0) != 0x04034b50 {
            return Err(zip_err("invalid LOC header (bad signature)"));
        }
        let skip = u16_at(&header, 26) + u16_at(&header, 28);
        f.seek(SeekFrom::Current(skip as i64))?;
        let mut data = vec![0u8; entry.compressed_size.max(0) as usize];
        f.read_exact(&mut data)?;
        match entry.method {
            STORED => Ok(Box::new(Cursor::new(data))),
            DEFLATED => Ok(Box::new(InflaterInputStream::with_inflater(Cursor::new(data), Inflater::with_nowrap(true), 512))),
            m => Err(zip_err(&format!("invalid compression method {m}"))),
        }
    }

    /// `close()`: entries are read on demand from the path, so nothing stays open.
    pub fn close(&self) -> io::Result<()> {
        Ok(())
    }
}

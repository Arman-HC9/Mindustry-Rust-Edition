//! `java.util.zip.ZipOutputStream` / `ZipEntry` (writing): entries are buffered and written as DEFLATED records with their sizes and CRC in the
//! local header (the Java stream uses data descriptors; readers accept both). The compressed bytes are not identical to Java's (zlib vs zlib-rs).

use std::io::{self, Write};

use flate2::write::DeflateEncoder;
use flate2::Compression;

struct Entry {
    name: String,
    crc: u32,
    compressed_size: u32,
    size: u32,
    offset: u32,
    dos_time: u16,
    dos_date: u16,
}

/// `ZipOutputStream`
pub struct ZipOutputStream<W: Write> {
    out: W,
    entries: Vec<Entry>,
    current: Option<(String, Vec<u8>)>,
    written: u32,
    finished: bool,
}

fn dos_time_date() -> (u16, u16) {
    let t = crate::rt::date::local_time(crate::rt::date::current_time_millis());
    let time = ((t.hour as u16) << 11) | ((t.minute as u16) << 5) | ((t.second as u16) / 2);
    let year = (t.year.max(1980) - 1980) as u16;
    let date = (year << 9) | ((t.month as u16) << 5) | (t.day as u16);
    (time, date)
}

impl<W: Write> ZipOutputStream<W> {
    /// `new ZipOutputStream(OutputStream out)`
    pub fn new(out: W) -> Self {
        ZipOutputStream { out, entries: Vec::new(), current: None, written: 0, finished: false }
    }

    /// `putNextEntry(ZipEntry e)`: a name ending with `/` is a directory.
    pub fn put_next_entry(&mut self, name: &str) -> io::Result<()> {
        self.close_entry()?;
        self.current = Some((name.to_string(), Vec::new()));
        Ok(())
    }

    /// `closeEntry()`
    pub fn close_entry(&mut self) -> io::Result<()> {
        let Some((name, data)) = self.current.take() else { return Ok(()) };
        let mut crc = flate2::Crc::new();
        crc.update(&data);
        let compressed = if name.ends_with('/') {
            Vec::new()
        } else {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(&data)?;
            enc.finish()?
        };
        let method: u16 = if name.ends_with('/') { 0 } else { 8 };
        let (dos_time, dos_date) = dos_time_date();
        let entry = Entry { name, crc: crc.sum(), compressed_size: compressed.len() as u32, size: data.len() as u32, offset: self.written, dos_time, dos_date };

        let mut header = Vec::new();
        header.extend_from_slice(&0x04034b50u32.to_le_bytes());
        header.extend_from_slice(&20u16.to_le_bytes()); // version needed
        header.extend_from_slice(&0x0800u16.to_le_bytes()); // flags: UTF-8 names
        header.extend_from_slice(&method.to_le_bytes());
        header.extend_from_slice(&entry.dos_time.to_le_bytes());
        header.extend_from_slice(&entry.dos_date.to_le_bytes());
        header.extend_from_slice(&entry.crc.to_le_bytes());
        header.extend_from_slice(&entry.compressed_size.to_le_bytes());
        header.extend_from_slice(&entry.size.to_le_bytes());
        header.extend_from_slice(&(entry.name.len() as u16).to_le_bytes());
        header.extend_from_slice(&0u16.to_le_bytes()); // extra length
        header.extend_from_slice(entry.name.as_bytes());
        self.out.write_all(&header)?;
        self.out.write_all(&compressed)?;
        self.written += (header.len() + compressed.len()) as u32;
        self.entries.push(entry);
        Ok(())
    }

    /// `finish()`: writes the central directory.
    pub fn finish(&mut self) -> io::Result<()> {
        if self.finished {
            return Ok(());
        }
        self.close_entry()?;
        let start = self.written;
        let mut dir = Vec::new();
        for e in &self.entries {
            let method: u16 = if e.name.ends_with('/') { 0 } else { 8 };
            dir.extend_from_slice(&0x02014b50u32.to_le_bytes());
            dir.extend_from_slice(&20u16.to_le_bytes()); // version made by
            dir.extend_from_slice(&20u16.to_le_bytes()); // version needed
            dir.extend_from_slice(&0x0800u16.to_le_bytes());
            dir.extend_from_slice(&method.to_le_bytes());
            dir.extend_from_slice(&e.dos_time.to_le_bytes());
            dir.extend_from_slice(&e.dos_date.to_le_bytes());
            dir.extend_from_slice(&e.crc.to_le_bytes());
            dir.extend_from_slice(&e.compressed_size.to_le_bytes());
            dir.extend_from_slice(&e.size.to_le_bytes());
            dir.extend_from_slice(&(e.name.len() as u16).to_le_bytes());
            dir.extend_from_slice(&0u16.to_le_bytes()); // extra
            dir.extend_from_slice(&0u16.to_le_bytes()); // comment
            dir.extend_from_slice(&0u16.to_le_bytes()); // disk
            dir.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
            dir.extend_from_slice(&0u32.to_le_bytes()); // external attrs
            dir.extend_from_slice(&e.offset.to_le_bytes());
            dir.extend_from_slice(e.name.as_bytes());
        }
        let mut end = Vec::new();
        end.extend_from_slice(&0x06054b50u32.to_le_bytes());
        end.extend_from_slice(&0u16.to_le_bytes());
        end.extend_from_slice(&0u16.to_le_bytes());
        end.extend_from_slice(&(self.entries.len() as u16).to_le_bytes());
        end.extend_from_slice(&(self.entries.len() as u16).to_le_bytes());
        end.extend_from_slice(&(dir.len() as u32).to_le_bytes());
        end.extend_from_slice(&start.to_le_bytes());
        end.extend_from_slice(&0u16.to_le_bytes());
        self.out.write_all(&dir)?;
        self.out.write_all(&end)?;
        self.out.flush()?;
        self.finished = true;
        Ok(())
    }

    /// `close()`
    pub fn close(mut self) -> io::Result<W> {
        self.finish()?;
        Ok(self.out)
    }
}

impl<W: Write> Write for ZipOutputStream<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match &mut self.current {
            Some((_, data)) => {
                data.extend_from_slice(buf);
                Ok(buf.len())
            }
            None => Err(io::Error::other("ZipException: no current ZIP entry")),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

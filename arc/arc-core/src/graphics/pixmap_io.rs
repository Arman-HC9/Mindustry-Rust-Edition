// port of: Arc-160.8/arc-core/src/arc/graphics/PixmapIO.java

//! Writes Pixmaps to various formats.
//!
//! Port notes: `IOException` becomes `std::io::Result`; `PngWriter` compresses with `rt::zip::Deflater`
//! (zlib-rs): the PNG is valid and decodes identically, but the compressed bytes may differ from the JDK's zlib.

use std::io::{self, Write};

use crate::files::fi::Fi;
use crate::graphics::color::Color;
use crate::graphics::pixmap::Pixmap;
use crate::rt::nio::ByteBuffer;
use crate::rt::throwable::try_catch;
use crate::rt::zip::{Crc32, DEFAULT_COMPRESSION, Deflater, DeflaterOutputStream, Inflater};
use crate::util::pack::Pack;

pub struct PixmapIO;

impl PixmapIO {
    /// Writes the pixmap as a PNG. See `PngWriter` to write out multiple PNGs with minimal allocation.
    /// Java: `writePng(Fi file, Pixmap pixmap)`
    pub fn write_png(file: &Fi, pixmap: &Pixmap) {
        let mut writer = PngWriter::with_capacity((pixmap.width as f32 * pixmap.height as f32 * 1.5) as i32); // Guess at deflated size.
        writer.set_flip_y(false);
        let r = writer.write_file(file, pixmap);
        writer.dispose();
        if let Err(ex) = r {
            panic!("ArcRuntimeException: Error writing PNG: {file} ({ex})");
        }
    }

    /// Reads a PNG file using the pure PNG decoder. Java: `readPNG(Fi file)`
    pub fn read_png(file: &Fi) -> Pixmap {
        match try_catch(|| {
            let mut reader = PngReader::new();
            let result = reader.read(&file.read_bytes());
            result.map(|r| Pixmap::new_buffer(r, reader.width, reader.height))
        }) {
            Ok(Ok(p)) => p,
            Ok(Err(e)) => panic!("ArcRuntimeException: Error reading PNG: {file} ({e})"),
            Err(e) => panic!("ArcRuntimeException: Error reading PNG: {file} ({e})"),
        }
    }

    /// Writes the pixmap as a PNG with compression. See `PngWriter` to configure the compression level, more efficiently flip the
    /// pixmap vertically, and to write out multiple PNGs with minimal allocation.
    pub fn write_png_bytes(pixmap: &Pixmap) -> io::Result<Vec<u8>> {
        let mut writer = PngWriter::with_capacity((pixmap.width as f32 * pixmap.height as f32 * 1.5) as i32); // Guess at deflated size.
        writer.set_flip_y(false);
        let mut stream = Vec::new();
        let r = writer.write(&mut stream, pixmap);
        writer.dispose();
        r.map(|_| stream)
    }

    /// Reads a PNG file using the pure PNG decoder. Java: `readPNG(byte[] bytes)`
    pub fn read_png_bytes(bytes: &[u8]) -> Pixmap {
        let mut reader = PngReader::new();
        match reader.read(bytes) {
            Ok(result) => Pixmap::new_buffer(result, reader.width, reader.height),
            Err(e) => panic!("ArcRuntimeException: Error reading PNG: {e}"),
        }
    }
}

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
const IHDR: i32 = 0x49484452;
const IDAT: i32 = 0x49444154;
const IEND: i32 = 0x49454E44;
const COLOR_ARGB: u8 = 6;
const COMPRESSION_DEFLATE: u8 = 0;
const FILTER_NONE: u8 = 0;
const INTERLACE_NONE: u8 = 0;

/// `ChunkBuffer`: a chunk being built, with its CRC.
struct ChunkBuffer {
    buffer: Vec<u8>,
    crc: Crc32,
}

impl ChunkBuffer {
    fn write_int(&mut self, v: i32) {
        self.write(&v.to_be_bytes());
    }

    fn write(&mut self, b: &[u8]) {
        self.buffer.extend_from_slice(b);
        self.crc.update(b);
    }

    fn end_chunk(&mut self, target: &mut dyn Write) -> io::Result<()> {
        target.write_all(&(self.buffer.len() as i32 - 4).to_be_bytes())?;
        target.write_all(&self.buffer)?;
        target.write_all(&(self.crc.get_value() as i32).to_be_bytes())?;
        self.buffer.clear();
        self.crc.reset();
        Ok(())
    }
}

impl Write for ChunkBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        ChunkBuffer::write(self, buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// PNG encoder with compression. An instance can be reused to encode multiple PNGs with minimal allocation.
pub struct PngWriter {
    buffer: ChunkBuffer,
    deflater: Option<Deflater>,
    level: i32,
    flip_y: bool,
}

impl PngWriter {
    pub fn new() -> Self {
        Self::with_capacity(128 * 128)
    }

    /// `PngWriter(int initialBufferSize)`
    pub fn with_capacity(initial_buffer_size: i32) -> Self {
        PngWriter {
            buffer: ChunkBuffer { buffer: Vec::with_capacity(initial_buffer_size.max(0) as usize), crc: Crc32::new() },
            deflater: Some(Deflater::new()),
            level: DEFAULT_COMPRESSION,
            flip_y: true,
        }
    }

    /// If true, the resulting PNG is flipped vertically. Default is true.
    pub fn set_flip_y(&mut self, flip_y: bool) {
        self.flip_y = flip_y;
    }

    /// Sets the deflate compression level. Default is `DEFAULT_COMPRESSION`.
    pub fn set_compression(&mut self, level: i32) {
        self.level = level;
        if let Some(d) = &mut self.deflater {
            d.set_level(level);
        }
    }

    /// Writes the pixmap to the stream without closing the stream.
    /// `write(Fi file, Pixmap pixmap)`
    pub fn write_file(&mut self, file: &Fi, pixmap: &Pixmap) -> io::Result<()> {
        let mut output = file.write();
        let r = self.write(&mut output, pixmap);
        let _ = output.flush();
        r
    }

    pub fn write(&mut self, output: &mut dyn Write, pixmap: &Pixmap) -> io::Result<()> {
        output.write_all(&SIGNATURE)?;

        self.buffer.write_int(IHDR);
        self.buffer.write_int(pixmap.width);
        self.buffer.write_int(pixmap.height);
        self.buffer.write(&[8]); // 8 bits per component.
        self.buffer.write(&[COLOR_ARGB]);
        self.buffer.write(&[COMPRESSION_DEFLATE]);
        self.buffer.write(&[FILTER_NONE]);
        self.buffer.write(&[INTERLACE_NONE]);
        self.buffer.end_chunk(output)?;

        self.buffer.write_int(IDAT);
        let mut deflater = self.deflater.take().expect("PngWriter disposed");
        deflater.reset();

        let line_len = (pixmap.width * 4) as usize;
        //1 extra byte for filter 0
        let mut cur_line = vec![0u8; line_len + 1];

        let pixels = pixmap.pixels.as_slice();
        {
            let mut deflater_output = DeflaterOutputStream::with_deflater(&mut self.buffer, deflater, 512);
            let h = pixmap.height;
            for y in 0..h {
                let py = if self.flip_y { h - y - 1 } else { y } as usize;
                cur_line[1..].copy_from_slice(&pixels[py * line_len..py * line_len + line_len]);
                deflater_output.write_all(&cur_line)?;
            }
            deflater_output.finish()?;
            deflater = std::mem::take(&mut deflater_output.def);
        }
        self.deflater = Some(deflater);
        self.buffer.end_chunk(output)?;

        self.buffer.write_int(IEND);
        self.buffer.end_chunk(output)?;

        output.flush()
    }

    pub fn dispose(&mut self) {
        if let Some(d) = &mut self.deflater {
            d.end();
        }
    }
}

/// Class based on https://github.com/Mike-C/lwjPNG, with many modifications
#[derive(Default)]
pub struct PngReader {
    /// Size fields are set after reading.
    pub width: i32,
    pub height: i32,
    pub bit_depth: i8,
    pub color_type: i8,
    pub compression: i8,
    pub filter: i8,
    pub interlace: i8,

    data_len: i32,
    cs: i32,
    img_data: Option<Vec<u8>>,
    palette: Vec<i32>,
}

const ctypeRgba: i8 = 6;
const ctypePalette: i8 = 3;
const ctypeRgb: i8 = 2;

/// `DataInputStream` over a byte array (big-endian reads; EOF → `EOFException`).
struct In<'a> {
    b: &'a [u8],
    p: usize,
}

impl In<'_> {
    fn available(&self) -> usize {
        self.b.len() - self.p
    }
    fn read_fully(&mut self, n: usize) -> io::Result<&[u8]> {
        if self.available() < n {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "EOFException"));
        }
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn read_int(&mut self) -> io::Result<i32> {
        let s = self.read_fully(4)?;
        Ok(i32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn read_byte(&mut self) -> io::Result<i8> {
        Ok(self.read_fully(1)?[0] as i8)
    }
    fn read_unsigned_byte(&mut self) -> io::Result<i32> {
        Ok(self.read_fully(1)?[0] as i32)
    }
    fn skip_bytes(&mut self, n: i32) {
        self.p += (n.max(0) as usize).min(self.available());
    }
}

impl PngReader {
    pub fn new() -> Self {
        Self::default()
    }

    /// `read(InputStream in)`: decodes the PNG and returns the RGBA8888 pixels (direct buffer, flipped for reading).
    pub fn read(&mut self, input: &[u8]) -> io::Result<ByteBuffer> {
        self.read_chunks(&mut In { b: input, p: 0 })?;

        let mut buf = ByteBuffer::allocate_direct(self.cs);
        self.get_image(&mut buf).map_err(io::Error::other)?;
        buf.flip();
        Ok(buf)
    }

    fn read_chunks(&mut self, input: &mut In) -> io::Result<()> {
        if self.img_data.is_none() && input.available() > 4 {
            let s = input.read_fully(8)?;
            let header = i64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]); //PNG signature
            if header != 0x89504e470d0a1a0au64 as i64 {
                let header_string = format!("{:x}", header);
                return Err(io::Error::other(if header_string.starts_with("ffd8ff") {
                    "This is a JPEG, not a PNG.".to_string()
                } else {
                    format!("This isn't a PNG. Header: 0x{header_string}")
                }));
            }
        } else if self.img_data.is_none() {
            self.width = 0;
            return Ok(());
        }
        self.data_len = 0;
        loop {
            let chunk_len = input.read_int()?; // Read the chunk length.
            if chunk_len <= 0 || chunk_len > 99998192 {
                break;
            }

            let chunk_type = input.read_int()?;
            if chunk_type == 0x49454e44 {
                //IEND
                break; // last chunk reached..
            }
            if chunk_type == 0x49444154 {
                //IDAT
                let s = input.read_fully(chunk_len as usize)?;
                let dl = self.data_len as usize;
                let img = self.img_data.as_mut().ok_or_else(|| io::Error::other("NullPointerException: IDAT before IHDR"))?;
                if dl + s.len() > img.len() {
                    return Err(io::Error::other("IndexOutOfBoundsException"));
                }
                img[dl..dl + s.len()].copy_from_slice(s);
                self.data_len += chunk_len;
            } else if chunk_type == 0x49484452 {
                //IHDR
                self.width = input.read_int()?;
                self.height = input.read_int()?;
                self.bit_depth = input.read_byte()?;
                self.color_type = input.read_byte()?;
                self.compression = input.read_byte()?;
                self.filter = input.read_byte()?;
                self.interlace = input.read_byte()?;

                self.cs = 4i32.wrapping_mul(self.width).wrapping_mul(self.height);
                self.img_data = Some(vec![0u8; input.available()]); //initialize image array

                //validation
                if self.bit_depth == 16 {
                    return Err(io::Error::other("16-bit depth is not supported."));
                }
                if self.color_type == ctypePalette && self.bit_depth < 4 {
                    return Err(io::Error::other(format!("Only PNG palettes with 4 or 8-bit depth are supported. Depth given: {}", self.bit_depth)));
                }
                if self.color_type != ctypePalette && self.color_type != ctypeRgb && self.color_type != ctypeRgba {
                    return Err(io::Error::other(format!("Unsupported color type: {} (Note that grayscale is not supported)", self.color_type)));
                }
                if self.interlace != 0 {
                    return Err(io::Error::other("PNG interlacing is not supported."));
                }
            } else if self.color_type == ctypePalette && chunk_type == 0x504c5445 {
                //PLTE
                let colors = chunk_len / 3;
                self.palette = vec![0; colors as usize];
                for i in 0..colors as usize {
                    let (r, g, b) = (input.read_unsigned_byte()?, input.read_unsigned_byte()?, input.read_unsigned_byte()?);
                    self.palette[i] = Color::pack_rgba(r, g, b, 255);
                }
            } else if self.color_type == ctypePalette && chunk_type == 0x74524e53 {
                //tRNS
                for i in 0..chunk_len as usize {
                    let a = input.read_unsigned_byte()?;
                    let p = self.palette.get_mut(i).ok_or_else(|| io::Error::other("ArrayIndexOutOfBoundsException"))?;
                    *p = (*p & 0xffffff00u32 as i32) | a;
                }
            } else {
                input.skip_bytes(chunk_len);
            }
            input.read_int()?; // checksum skip
        }
        Ok(())
    }

    fn get_image(&mut self, bb: &mut ByteBuffer) -> Result<(), String> {
        //bpx bytes per pixel, wT total output width, v scanline width
        let bpx: usize = if self.color_type == ctypePalette { 1 } else if self.color_type == ctypeRgb { 3 } else { 4 };
        let w_t = (self.width * 4) as usize;
        let v = (if self.bit_depth == 4 { self.width / 2 } else { self.width }) as usize * bpx + 1; // scanLine width

        let img = self.img_data.take().unwrap_or_default();
        let mut inflater = Inflater::new();
        inflater.set_input(&img[..self.data_len as usize]);

        let mut prev = vec![0u8; w_t + 1];
        let mut row = vec![0u8; w_t + 1]; // every row contains filter byte

        for _s in 0..self.height {
            // scanLine
            //inflating each line is the bottleneck here, but unfortunately there's nothing I can do about it
            inflater.inflate(&mut row[0..v])?;
            let first = row[0];
            let mut i = 1usize;

            if first != 0 {
                //apply filters
                if first == 1 {
                    i += bpx;
                    while i < v {
                        row[i] = row[i].wrapping_add(row[i - bpx]);
                        i += 1;
                    }
                } else if first == 2 {
                    while i < v {
                        row[i] = row[i].wrapping_add(prev[i]);
                        i += 1;
                    }
                } else if first == 3 {
                    while i < bpx + 1 {
                        row[i] = row[i].wrapping_add(prev[i] >> 1);
                        i += 1;
                    }
                    while i < v {
                        row[i] = row[i].wrapping_add(((prev[i] as i32 + row[i - bpx] as i32) >> 1) as u8);
                        i += 1;
                    }
                } else {
                    while i < bpx + 1 {
                        row[i] = row[i].wrapping_add(prev[i]);
                        i += 1;
                    }
                    while i < v {
                        row[i] = row[i].wrapping_add(Self::paeth(row[i - bpx] as i32, prev[i] as i32, prev[i - bpx] as i32) as u8);
                        i += 1;
                    }
                }
            }

            //format output, normal mode
            if bpx == 3 {
                //this could probably made faster, but ehhh
                i = 1;
                while i < v {
                    let w = i32::from_be_bytes([row[i], row[i + 1], row[i + 2], row[i + 3]]);
                    bb.put_int((w & 0xFFFFFF00u32 as i32).wrapping_add(0xFF));
                    i += bpx;
                }
            } else if bpx == 1 {
                //palette
                //when bitDepth is 4, split every byte in two
                let pal = |k: i32| -> Result<i32, String> { self.palette.get(k as usize).copied().ok_or_else(|| "ArrayIndexOutOfBoundsException".to_string()) };
                i = 1;
                while i < v {
                    if self.bit_depth == 4 {
                        bb.put_int(pal(Pack::left_byte(row[i] as i8) as i32)?);
                        bb.put_int(pal(Pack::right_byte(row[i] as i8) as i32)?);
                    } else {
                        bb.put_int(pal(row[i] as i32)?);
                    }
                    i += bpx;
                }
            } else {
                bb.put_bytes(&row[1..v]);
            }
            std::mem::swap(&mut prev, &mut row);
        }
        let cap = bb.capacity();
        bb.set_position(cap);
        Ok(())
    }

    fn ab(a: i32) -> i32 {
        let b = a >> 8;
        (a ^ b) - b
    }

    fn paeth(a: i32, b: i32, c: i32) -> i32 {
        let mut pa = b - c;
        let mut pb = a - c;
        let pc = Self::ab(pa + pb);
        pa = Self::ab(pa);
        pb = Self::ab(pb);
        if pa <= pb && pa <= pc {
            a
        } else if pb <= pc {
            b
        } else {
            c
        }
    }
}

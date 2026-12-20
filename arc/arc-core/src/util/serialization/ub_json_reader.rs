// port of: Arc-160.8/arc-core/src/arc/util/serialization/UBJsonReader.java

use super::base_json_reader::BaseJsonReader;
use super::json_value::{JsonValue, ValueType};
use super::serialization_exception::SerializationException;
use crate::rt::java::{long_bits_to_double, int_bits_to_float};
use std::io::{self, BufRead, BufReader, Read};

/// `ArcRuntimeException` raised while parsing: carried as an `io::Error` (kind `InvalidData`).
fn arc_runtime(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("ArcRuntimeException: {msg}"))
}

/// Big-endian reads (`DataInputStream`) over a `BufRead`; `available()` is "not at end of stream"
/// (what Java's `din.available() > 0` checks for the streams it is used with).
struct Din<'a, R: BufRead + ?Sized>(&'a mut R);

impl<R: BufRead + ?Sized> Din<'_, R> {
    fn read_fully(&mut self, b: &mut [u8]) -> io::Result<()> {
        self.0.read_exact(b).map_err(|e| if e.kind() == io::ErrorKind::UnexpectedEof { crate::rt::jio::eof_error() } else { e })
    }
    fn arr<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut b = [0u8; N];
        self.read_fully(&mut b)?;
        Ok(b)
    }
    fn read_byte(&mut self) -> io::Result<i8> {
        Ok(self.arr::<1>()?[0] as i8)
    }
    fn read_short(&mut self) -> io::Result<i16> {
        Ok(i16::from_be_bytes(self.arr()?))
    }
    fn read_char(&mut self) -> io::Result<u16> {
        Ok(u16::from_be_bytes(self.arr()?))
    }
    fn read_int(&mut self) -> io::Result<i32> {
        Ok(i32::from_be_bytes(self.arr()?))
    }
    fn read_long(&mut self) -> io::Result<i64> {
        Ok(i64::from_be_bytes(self.arr()?))
    }
    fn read_float(&mut self) -> io::Result<f32> {
        Ok(int_bits_to_float(self.read_int()?))
    }
    fn read_double(&mut self) -> io::Result<f64> {
        Ok(long_bits_to_double(self.read_long()?))
    }
    fn available(&mut self) -> io::Result<bool> {
        Ok(!self.0.fill_buf()?.is_empty())
    }
}

/// Lightweight UBJSON parser.
///
/// The default behavior is to parse the JSON into a DOM containing {@link JsonValue} objects.
/// The input is a `BufRead`: only the bytes of the value are consumed, so a stream can be read further after
/// [`UBJsonReader::parse_without_closing`].
/// @author Xoppa
#[derive(Default)]
pub struct UBJsonReader;

impl UBJsonReader {
    pub fn new() -> Self {
        UBJsonReader
    }

    /// `parse(DataInputStream din)` (the stream is consumed).
    pub fn parse<R: BufRead + ?Sized>(&mut self, din: &mut R) -> io::Result<JsonValue> {
        self.parse_without_closing(din)
    }

    /// `parseWihoutClosing(DataInputStream din)`
    pub fn parse_without_closing<R: BufRead + ?Sized>(&mut self, din: &mut R) -> io::Result<JsonValue> {
        let mut d = Din(din);
        let type_ = d.read_byte()?;
        Self::parse_type(&mut d, type_)
    }

    fn parse_type<R: BufRead + ?Sized>(din: &mut Din<R>, type_: i8) -> io::Result<JsonValue> {
        let t = type_ as u8;
        Ok(match t {
            b'[' => return Self::parse_array(din),
            b'{' => return Self::parse_object(din),
            b'Z' => JsonValue::new(ValueType::nullValue),
            b'T' => JsonValue::from_bool(true),
            b'F' => JsonValue::from_bool(false),
            b'B' | b'U' => JsonValue::from_long(Self::read_uchar(din)? as i64),
            b'i' => JsonValue::from_long(din.read_byte()? as i64),
            b'I' => JsonValue::from_long(din.read_short()? as i64),
            b'l' => JsonValue::from_long(din.read_int()? as i64),
            b'L' => JsonValue::from_long(din.read_long()?),
            b'd' => JsonValue::from_double(din.read_float()? as f64),
            b'D' => JsonValue::from_double(din.read_double()?),
            b's' | b'S' => JsonValue::from_string(Some(&Self::parse_string(din, false, type_)?)),
            b'a' | b'A' => return Self::parse_data(din, type_),
            b'C' => JsonValue::from_long(din.read_char()? as i64),
            _ => return Err(arc_runtime("Unrecognized data type")),
        })
    }

    /// Links `val` after `prev` (or as first child) like the Java loops.
    fn link(result: &JsonValue, prev: &Option<JsonValue>, val: &JsonValue, set_prev: bool) {
        val.set_parent(Some(result));
        match prev {
            Some(p) => {
                if set_prev {
                    val.set_prev(Some(p));
                }
                p.set_next(Some(val.clone()));
                result.set_size(result.size() + 1);
            }
            None => {
                result.set_child(Some(val.clone()));
                result.set_size(1);
            }
        }
    }

    fn parse_array<R: BufRead + ?Sized>(din: &mut Din<R>) -> io::Result<JsonValue> {
        let result = JsonValue::new(ValueType::array);
        let mut type_ = din.read_byte()?;
        let mut value_type: i8 = 0;
        if type_ == b'$' as i8 {
            value_type = din.read_byte()?;
            type_ = din.read_byte()?;
        }
        let mut size: i64 = -1;
        if type_ == b'#' as i8 {
            size = Self::parse_size(din, false, -1)?;
            if size < 0 {
                return Err(arc_runtime("Unrecognized data type"));
            }
            if size == 0 {
                return Ok(result);
            }
            type_ = if value_type == 0 { din.read_byte()? } else { value_type };
        }
        let mut prev: Option<JsonValue> = None;
        let mut c: i64 = 0;
        while din.available()? && type_ != b']' as i8 {
            let val = Self::parse_type(din, type_)?;
            Self::link(&result, &prev, &val, true);
            prev = Some(val);
            if size > 0 {
                c += 1;
                if c >= size {
                    break;
                }
            }
            type_ = if value_type == 0 { din.read_byte()? } else { value_type };
        }
        Ok(result)
    }

    fn parse_object<R: BufRead + ?Sized>(din: &mut Din<R>) -> io::Result<JsonValue> {
        let result = JsonValue::new(ValueType::object);
        let mut type_ = din.read_byte()?;
        let mut value_type: i8 = 0;
        if type_ == b'$' as i8 {
            value_type = din.read_byte()?;
            type_ = din.read_byte()?;
        }
        let mut size: i64 = -1;
        if type_ == b'#' as i8 {
            size = Self::parse_size(din, false, -1)?;
            if size < 0 {
                return Err(arc_runtime("Unrecognized data type"));
            }
            if size == 0 {
                return Ok(result);
            }
            type_ = din.read_byte()?;
        }
        let mut prev: Option<JsonValue> = None;
        let mut c: i64 = 0;
        while din.available()? && type_ != b'}' as i8 {
            let key = Self::parse_string(din, true, type_)?;
            let vt = if value_type == 0 { din.read_byte()? } else { value_type };
            let child = Self::parse_type(din, vt)?;
            child.set_name(Some(&key));
            Self::link(&result, &prev, &child, true);
            prev = Some(child);
            if size > 0 {
                c += 1;
                if c >= size {
                    break;
                }
            }
            type_ = din.read_byte()?;
        }
        Ok(result)
    }

    fn parse_data<R: BufRead + ?Sized>(din: &mut Din<R>, block_type: i8) -> io::Result<JsonValue> {
        // FIXME: a/A is currently not following the specs because it lacks strong typed, fixed sized containers,
        // see: https://github.com/thebuzzmedia/universal-binary-json/issues/27
        let data_type = din.read_byte()?;
        let size = if block_type == b'A' as i8 { Self::read_uint(din)? } else { Self::read_uchar(din)? as i64 };
        let result = JsonValue::new(ValueType::array);
        let mut prev: Option<JsonValue> = None;
        let mut i = 0;
        while i < size {
            let val = Self::parse_type(din, data_type)?;
            // (Java does not set `prev` here)
            Self::link(&result, &prev, &val, false);
            prev = Some(val);
            i += 1;
        }
        Ok(result)
    }

    fn parse_string<R: BufRead + ?Sized>(din: &mut Din<R>, s_optional: bool, type_: i8) -> io::Result<String> {
        let mut size: i64 = -1;
        if type_ == b'S' as i8 {
            size = Self::parse_size(din, true, -1)?;
        } else if type_ == b's' as i8 {
            size = Self::read_uchar(din)? as i64;
        } else if s_optional {
            size = Self::parse_size_typed(din, type_, false, -1)?;
        }
        if size < 0 {
            return Err(arc_runtime("Unrecognized data type, string expected"));
        }
        if size > 0 {
            Self::read_string(din, size)
        } else {
            Ok(String::new())
        }
    }

    fn parse_size<R: BufRead + ?Sized>(din: &mut Din<R>, use_int_on_error: bool, default_value: i64) -> io::Result<i64> {
        let t = din.read_byte()?;
        Self::parse_size_typed(din, t, use_int_on_error, default_value)
    }

    fn parse_size_typed<R: BufRead + ?Sized>(din: &mut Din<R>, type_: i8, use_int_on_error: bool, default_value: i64) -> io::Result<i64> {
        match type_ as u8 {
            b'i' => return Ok(Self::read_uchar(din)? as i64),
            b'I' => return Ok(Self::read_ushort(din)? as i64),
            b'l' => return Self::read_uint(din),
            b'L' => return din.read_long(),
            _ => {}
        }
        if use_int_on_error {
            let mut result = ((type_ as i64) & 0xFF) << 24;
            result |= ((din.read_byte()? as i64) & 0xFF) << 16;
            result |= ((din.read_byte()? as i64) & 0xFF) << 8;
            result |= (din.read_byte()? as i64) & 0xFF;
            return Ok(result);
        }
        Ok(default_value)
    }

    fn read_uchar<R: BufRead + ?Sized>(din: &mut Din<R>) -> io::Result<i16> {
        Ok((din.read_byte()? as i16) & 0xFF)
    }

    fn read_ushort<R: BufRead + ?Sized>(din: &mut Din<R>) -> io::Result<i32> {
        Ok((din.read_short()? as i32) & 0xFFFF)
    }

    /// (Java: `(long)din.readInt()`, sign-extended)
    fn read_uint<R: BufRead + ?Sized>(din: &mut Din<R>) -> io::Result<i64> {
        Ok(din.read_int()? as i64)
    }

    fn read_string<R: BufRead + ?Sized>(din: &mut Din<R>, size: i64) -> io::Result<String> {
        let n = size as i32;
        if n < 0 {
            return Err(io::Error::other(format!("NegativeArraySizeException: {n}")));
        }
        let mut data = vec![0u8; n as usize];
        din.read_fully(&mut data)?;
        Ok(String::from_utf8_lossy(&data).into_owned())
    }
}

impl BaseJsonReader for UBJsonReader {
    /// `parse(InputStream input)`: `IOException`s become `SerializationException`s.
    /// (Java's unchecked `ArcRuntimeException` for bad data is reported the same way here.)
    fn try_parse_stream(&mut self, input: &mut dyn Read) -> Result<JsonValue, SerializationException> {
        let mut r = BufReader::new(input);
        Ok(self.parse(&mut r)?)
    }

    /// `parse(Fi file)`: `parse(file.read(8192))`.
    fn try_parse_file(&mut self, file: &crate::files::fi::Fi) -> Result<JsonValue, SerializationException> {
        super::base_json_reader::wrap_file_errors(file, || Ok(self.parse(&mut file.read_buffered(8192))?))
    }
}

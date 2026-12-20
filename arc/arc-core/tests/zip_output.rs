//! `ZipOutputStream` writes archives that `ZipFile` (and the system `unzip`) read back.
use std::io::{Read, Write};

use arc_core::rt::zip_file::ZipFile;
use arc_core::rt::zip_output::ZipOutputStream;

#[test]
fn zip_round_trip() {
    let path = std::env::temp_dir().join(format!("zip-out-{}.zip", std::process::id()));
    {
        let f = std::fs::File::create(&path).unwrap();
        let mut z = ZipOutputStream::new(f);
        z.put_next_entry("dir/").unwrap();
        z.close_entry().unwrap();
        z.put_next_entry("dir/a.txt").unwrap();
        z.write_all(b"hello hello hello hello").unwrap();
        z.put_next_entry("b.bin").unwrap();
        z.write_all(&[0u8, 1, 2, 3, 255]).unwrap();
        z.close().unwrap();
    }
    let zf = ZipFile::open(&path).unwrap();
    assert_eq!(zf.size(), 3);
    let e = zf.get_entry("dir/a.txt").unwrap().clone();
    let mut s = String::new();
    zf.get_input_stream(&e).unwrap().read_to_string(&mut s).unwrap();
    assert_eq!(s, "hello hello hello hello");
    let e = zf.get_entry("b.bin").unwrap().clone();
    let mut b = Vec::new();
    zf.get_input_stream(&e).unwrap().read_to_end(&mut b).unwrap();
    assert_eq!(b, vec![0, 1, 2, 3, 255]);
    assert!(zf.get_entry("dir/").unwrap().is_directory());
    if let Ok(out) = std::process::Command::new("unzip").arg("-t").arg(&path).output() {
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
    }
    let _ = std::fs::remove_file(&path);
}

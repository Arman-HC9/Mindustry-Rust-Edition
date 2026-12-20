//! `Fi` overloads of the JSON readers and of `Json` (toJson/fromJson/parse with files).

use arc_core::files::fi::Fi;
use arc_core::rt::reflect::{self as r, DynList, Value};
use arc_core::util::serialization::base_json_reader::BaseJsonReader;
use arc_core::util::serialization::json::Json;
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::ub_json_reader::UBJsonReader;

#[test]
fn json_files() {
    let dir = Fi::temp_directory("jsonfiles");
    let f = dir.child("a.json");
    let mut json = Json::new();
    let list = DynList::with_items(&r::SEQ, vec![Value::str("x"), Value::str("3")]);
    json.to_json_file_typed(&list, Some(&r::SEQ), Some(&r::STRING), &f).unwrap();
    assert_eq!(f.read_string(), "[x,3]");
    let back = json.from_json_file_elem(Some(&r::SEQ), Some(&r::STRING), &f).unwrap();
    assert_eq!(back.to_java_string(), "[x, 3]");
    assert_eq!(JsonReader::new().parse_file(&f).to_string(), "[\nx\n3\n]");

    let missing = dir.child("missing.json");
    let err = JsonReader::new().try_parse_file(&missing).unwrap_err();
    assert!(err.to_throwable().to_string().contains("Error parsing file: "), "{}", err.to_throwable());
    let err = json.from_json_file(Some(&r::SEQ), &missing).unwrap_err();
    assert!(err.to_throwable().to_string().contains("Error reading file: "));

    // UBJSON: an int8 value
    let u = dir.child("a.ubj");
    u.write_bytes(&[b'i', 5]);
    assert_eq!(UBJsonReader::new().parse_file(&u).as_int(), 5);
    dir.delete_directory();
}

//! Oracle for arc.files (golden: oracle/golden/FiOracle.txt).
#![cfg(not(windows))]

use std::panic::{AssertUnwindSafe, catch_unwind};

use arc_core::files::fi::Fi;
use arc_core::files::zip_fi::ZipFi;
use arc_core::files_class::FileType;
use arc_core::rt::java::string_hash;
use arc_core::rt::throwable::Throwable;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn safe(f: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(s) => s,
        Err(p) => format!("EX {}", Throwable::from_panic(p.as_ref()).simple_name()),
    }
}

fn list(base: &str, files: &[Fi]) -> String {
    let mut s: Vec<String> = files.iter().map(|f| format!("{}{}", &f.path()[base.len()..], if f.is_directory() { "/D" } else { "" })).collect();
    s.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    s.join(",")
}

fn walk_zip(out: &mut Vec<String>, f: &Fi, depth: i32) {
    let p = f.parent_opt();
    out.push(format!(
        "z {depth} path={} name={} str={f} dir={} len={} ext={} parent={}",
        f.path(),
        f.name(),
        f.is_directory(),
        f.length(),
        f.extension(),
        p.map(|p| p.path()).unwrap_or_else(|| "null".into())
    ));
    for c in f.list() {
        walk_zip(out, &c, depth + 1);
    }
}

#[test]
fn fi_matches_java() {
    std::panic::set_hook(Box::new(|_| {}));
    let golden = include_str!("../../../oracle/golden/FiOracle.txt");
    let mut out: Vec<String> = Vec::new();

    let paths = [
        "a/b/c.txt", "/abs/x.tar.gz", "", "/", "noext", ".hidden", "dir/", "a//b", "a\\b.c", "/a", "a", "x/.y", "dots.in.dir/file",
        "dir.d/noext", "é/ü.ß", "//double//slash//",
    ];
    let types = [FileType::absolute, FileType::local, FileType::classpath];
    for p in paths {
        for t in types {
            let f = Fi::with_type(p, t);
            out.push(format!(
                "[{p}] {t} path={} name={} ext={} nwe={} pwe={} str={f} parent={} pparent={} child={} sib={} ph={} extEq={},{}",
                f.path(),
                f.name(),
                f.extension(),
                f.name_without_extension(),
                f.path_without_extension(),
                safe(|| f.parent().path()),
                safe(|| f.parent().parent().path()),
                safe(|| f.child("k.v").path()),
                safe(|| f.sibling("s").path()),
                string_hash(&f.path()),
                f.ext_equals("TXT"),
                f.ext_equals("gz"),
            ));
        }
    }
    for a in paths {
        let mut sb = format!("cmp [{a}]");
        for b in paths {
            sb.push_str(&format!(" {}", Fi::new(a).compare_to(&Fi::new(b)).signum()));
        }
        out.push(sb);
        out.push(format!("eq [{a}] {} {}", Fi::new(a) == Fi::new(a), Fi::new(a) == Fi::with_type(a, FileType::local)));
    }

    // the zip archive written by Java
    let zip_line = golden.lines().find(|l| l.starts_with("zip ")).unwrap();
    out.push(zip_line.to_string());
    let tmp = Fi::temp_file("fioracle");
    tmp.write_bytes(&unhex(&zip_line[4..]));
    let root = ZipFi::new(&tmp);
    walk_zip(&mut out, &root, 0);
    out.push(format!(
        "zchild {} {} {} {} {} {}",
        root.child("mod.json").read_string(),
        root.child("missing").exists(),
        root.child("missing").path(),
        root.child("scripts").child("main.js").read_string(),
        root.child("stored.txt").read_string(),
        root.child("stored.txt").length()
    ));
    out.push(format!(
        "zparent {} {} {}",
        root.parent_opt().is_none(),
        root.child("scripts").child("main.js").parent().path(),
        root.child("scripts").parent().path().is_empty()
    ));
    tmp.delete();

    //filesystem operations
    let dir = Fi::temp_directory("fioracle");
    let base = dir.path();
    let a = dir.child("a/b/c.txt");
    a.write_string("héllo");
    a.write_string_append(" wörld", true);
    out.push(format!(
        "fs read={} len={} bytes={} exists={} dir={}",
        a.read_string(),
        a.length(),
        hex(&a.read_bytes()),
        a.exists(),
        dir.child("a").is_directory()
    ));
    dir.child("a/d.bin").write_bytes(&[1, 2, 3, 4, 5]);
    dir.child("a/e/f.txt").write_string("f");
    out.push(format!(
        "fs list={} suffix={} all={}",
        list(&base, &dir.child("a").list()),
        list(&base, &dir.child("a").list_suffix(".bin")),
        dir.find_all().size()
    ));
    dir.child("a").copy_to(&dir.child("copy"));
    out.push(format!("fs copy={} {}", list(&base, &dir.child("copy").list()), list(&base, &dir.child("copy/a").list())));
    dir.child("a/d.bin").move_to(&dir.child("moved.bin"));
    out.push(format!(
        "fs moved={} {} {}",
        dir.child("moved.bin").exists(),
        dir.child("a/d.bin").exists(),
        hex(&dir.child("moved.bin").read_bytes())
    ));
    dir.child("copy").copy_files_to(&dir.child("copy2"));
    out.push(format!("fs copy2={}", list(&base, &dir.child("copy2").list())));
    dir.child("copy").empty_directory_tree(true);
    out.push(format!("fs empty={} {}", list(&base, &dir.child("copy/a").list()), list(&base, &dir.child("copy/a/e").list())));
    out.push(format!(
        "fs del={} {} {}",
        dir.child("copy").delete(),
        dir.child("copy").delete_directory(),
        dir.child("copy").exists()
    ));
    out.push(format!("fs mkdirs={} {}", dir.child("m/n").mkdirs(), dir.child("m/n").mkdirs()));
    out.push(format!(
        "fs readMissing={} len={} lm={}",
        safe(|| dir.child("missing").read_string()),
        dir.child("missing").length(),
        dir.child("missing").last_modified()
    ));
    out.push(format!("fs sha={}", hex(&a.sha256())));
    dir.delete_directory();
    out.push(format!("fs gone={}", dir.exists()));
    let _ = std::panic::take_hook();

    let expected: Vec<&str> = golden.lines().collect();
    assert_eq!(out.len(), expected.len(), "line count");
    for (i, (a, b)) in out.iter().zip(expected.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
}

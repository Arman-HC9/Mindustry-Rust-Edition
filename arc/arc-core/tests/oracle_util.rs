//! Differential test against Java (golden: oracle/golden/UtilOracle.txt).
use arc_core::graphics::color::{self, Color};
use arc_core::graphics::colors::Colors;
use arc_core::rt::java::{JavaHash, double_to_long_bits, float_to_int_bits as fb, float_to_string as fs};
use arc_core::struct_::bits::Bits;
use arc_core::struct_::grid_map::GridMap;
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::struct_::int_int_map::IntIntMap;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::long_map::LongMap;
use arc_core::struct_::ordered_map::OrderedMap;
use arc_core::struct_::ordered_set::OrderedSet;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::strings::Strings;

fn arr(a: &[i32]) -> String {
    format!("[{}]", a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}

fn run() -> Vec<String> {
    let mut out = Vec::new();
    let nums = [
        "12", "-7", "+3", "abc", "", "-", "2147483647", "2147483648", "-2147483648", "1.5", "1e3", "-2.25e-2", ".5", "5.", "3f",
        "1.2.3", "0x10", "  4", "123456789012345678901234", "1.0000001", "99999999999999999999.5", "-0", "7e", "1e400",
    ];
    for s in nums {
        out.push(format!(
            "num '{}' {} {} {} {} {} {}",
            s,
            Strings::parse_int(s),
            Strings::parse_long_or(s, -1),
            double_to_long_bits(Strings::parse_double(s, -1.5)),
            fb(Strings::parse_float(s)),
            Strings::can_parse_int(s),
            Strings::can_parse_float(s)
        ));
    }
    let fx: [f32; 12] = [0.0, 1.0, -1.0, 0.5, 0.123456, -3.14159, 1234.5678, 0.001, 99.999, 2.675, 1e-5, 100.0];
    for f in fx {
        let mut sb = format!("fixed {}", fb(f));
        for d in 0..=4 {
            sb += &format!(" {}", Strings::fixed(f, d));
        }
        for d in 0..=4 {
            sb += &format!(" {}", Strings::auto_fixed(f, d));
        }
        out.push(sb);
    }
    let bytes: [i64; 10] = [0, 999, 1000, 1500, 999_949, 999_950, 1_234_567, -5_000_000, 12_345_678_901, i64::MAX];
    for b in bytes {
        out.push(format!("bytes {} | {}", Strings::format_byte_count(b), Strings::format_millis(b)));
    }
    let texts = ["[red]hello[] world", "[[escaped", "[#ff00ff]x[#abc]y[#12]z", "[unknown]a", "[scarlet]b[]", "plain", "[", "a[]b", "\u{E000}g\u{F8FF}h"];
    for t in texts {
        out.push(format!("strip {}|{}", Strings::strip_colors(t), Strings::strip_glyphs(t)));
    }
    let names = ["con", "CON.msch", "com1.txt", "LPT9", "comx", "a/b:c*?", ".", "..", "nul.", "aux.x\ny", "ok'name!"];
    for n in names {
        // the golden file splits "aux.x\ny" over two lines
        for line in format!("file {} {}", Strings::sanitize_filename(n), Strings::is_safe_filename(n)).split('\n') {
            out.push(line.to_string());
        }
    }
    let words = ["kebab-case_word", "CamelCaseWord", "Space Separated", "test_string", "aBc", ""];
    for w in words {
        out.push(format!(
            "case {}|{}|{}|{}|{}",
            Strings::kebab_to_camel(w),
            Strings::camel_to_kebab(w),
            Strings::capitalize(w),
            Strings::insert_spaces(w),
            Strings::camelize(w)
        ));
    }
    out.push(format!(
        "lev {} {} {} {}",
        Strings::levenshtein("kitten", "sitting"),
        fb(Strings::biased_levenshtein("Copper", "copper wall")),
        fb(Strings::biased_levenshtein("abc", "xbz")),
        fb(Strings::biased_levenshtein("lead", "plead x"))
    ));
    out.push(format!("enc {}", Strings::encode("a b&c=d/é~*._-")));
    out.push(format!("fmt {}", Strings::format("@ + @ = @ @", &[&1, &fs(2.5), &"x"])));
    out.push(format!(
        "ver {} {} {} {} {}",
        arr(&Strings::sanitize_version(Some("v1.2.3-beta")).unwrap()),
        arr(&Strings::sanitize_version(Some("146")).unwrap()),
        Strings::sanitize_version(Some("1.2.3.4.5")).map_or("null".to_string(), |v| arr(&v)),
        Strings::check_newer_semver(Some("v2.0"), Some("1.9.9")),
        Strings::check_newer_semver(Some("abc"), Some("abd"))
    ));
    out.push(format!("hex {}", Strings::bytes_to_hex(&Strings::sha256("mindustry"))));
    out.push(format!("deflate {}", Strings::bytes_to_hex(&Strings::deflate("hello hello hello hello world, deflate me please"))));
    out.push(format!(
        "count {} {} {} {}",
        Strings::count_str("aXbXXc", "X"),
        Strings::count_str("abababa", "aba"),
        Strings::truncate("abcdef", 3),
        Strings::truncate_ellipsis("ab", 3, "...")
    ));
    out.push(format!("anim {}", Strings::animated(17.5, 4, 2.0, "ab")));

    let mut c = Color::value_of("38d667");
    out.push(format!(
        "color {} {} {} {} {} {} {}",
        c,
        c.java_hash(),
        fb(c.to_float_bits()),
        c.abgr(),
        fb(c.hue()),
        fb(c.saturation()),
        fb(c.value())
    ));
    c.shift_hue(77.0).mul_f(0.8).lerp(&Color::royal, 0.3);
    out.push(format!("color2 {} {} {}", c, c.rgba(), arr(&Color::rgb_to_hsv_color(&c))));
    let h = Color::hsv_to_rgb(200.0, 50.0, 80.0);
    out.push(format!(
        "hsv {} {} {} {} {} {}",
        h,
        *Color::new().from_hsv(123.0, 0.4, 0.9),
        Color::muli(0x80ff40c0u32 as i32, 0x40ff80ffu32 as i32),
        Color::muli_f(0x80ff40c0u32 as i32, 1.7),
        fb(color::whiteFloatBits()),
        Color::float_to_int_color(color::whiteFloatBits())
    ));
    let mut cs = String::from("colors");
    for (k, v) in Colors::get_colors().entries() {
        cs += &format!(" {k}={v}");
    }
    out.push(cs);
    let mut tmp = Color::new();
    out.push(format!(
        "parsecolor {} {} {} {}",
        Strings::parse_color("#ff8000"),
        Strings::parse_color("scarlet"),
        Strings::parse_color("zzz"),
        Strings::parse_color_or_null(&mut tmp, Some("12345")).map_or("null".to_string(), |c| c.to_string())
    ));

    let mut bits = Bits::with_bits(10);
    bits.set(3);
    bits.set(70);
    bits.set_range(5, 68);
    bits.flip(6);
    bits.clear_bit(40);
    let mut o = Bits::new();
    o.set(1);
    o.set(200);
    let mut b2 = Bits::new();
    b2.set(3);
    b2.set(9);
    let l1 = format!(
        "bits {} {} {} {} {} {} {}",
        bits.length(),
        bits.num_bits(),
        bits.next_set_bit(7),
        bits.next_clear_bit(5),
        bits.java_hash(),
        bits.intersects(&o),
        bits.contains_all(&b2)
    );
    let gs = bits.get_and_set(3);
    let gc = bits.get_and_clear(70);
    out.push(format!("{l1} {gs} {gc}"));
    bits.or(&o);
    out.push(format!("bits2 {} {} {} {}", bits.length(), bits.num_bits(), bits.java_hash(), bits == o));
    bits.and(&b2);
    out.push(format!("bits3 {} {} {} {}", bits.length(), bits.num_bits(), bits.java_hash(), bits.is_empty()));

    let mut is = IntSet::new();
    let mut i = -30;
    while i < 70 {
        is.add(i * 17);
        i += 3;
    }
    is.remove(0);
    is.remove(51);
    is.add(0);
    out.push(format!("intset {} {} {} {}", is, is.java_hash(), is.first(), is.size()));
    let mut iim = IntIntMap::new();
    for i in 0..50 {
        iim.put(i * 7 - 50, i * i);
    }
    iim.remove(-8);
    out.push(format!("intint {} {} {} {} {}", iim, iim.java_hash(), iim.get(-1), iim.get_or(13, 77), iim.find_key(49, -999)));
    let mut ifm = IntFloatMap::new();
    for i in 0..30 {
        ifm.put(i * 1000, i as f32 / 7.0);
    }
    out.push(format!("intfloat {} {}", ifm, ifm.java_hash()));
    let mut lm: LongMap<String> = LongMap::new();
    for i in 0..40i64 {
        lm.put(i * 0x1_0000_0001 - 300, format!("v{i}"));
    }
    let mut ls = String::from("longmap");
    for k in lm.keys() {
        ls += &format!(" {k}");
    }
    out.push(format!("{} {}", ls, lm.java_hash()));
    let mut om: OrderedMap<String, i32> = OrderedMap::new();
    for i in 0..20 {
        om.put(format!("k{}", i * 13 % 20), i);
    }
    om.remove(&"k5".to_string());
    om.alter(&"k7".to_string(), "seven".to_string());
    om.remove_index(2);
    out.push(format!("ordered {} {}", om, om.java_hash()));
    let mut os: OrderedSet<String> = OrderedSet::new();
    for i in 0..15 {
        os.add(format!("s{}", i * 4 % 15));
    }
    os.remove(&"s8".to_string());
    os.add_at("snew".to_string(), 0);
    os.alter_index(3, "three".to_string());
    out.push(format!("oset {} {}", os, os.java_hash()));
    let mut gm: GridMap<String> = GridMap::new();
    gm.put(-3, 5, "a".into());
    gm.put(100000, -2, "b".into());
    gm.put(0, 0, "c".into());
    let mut gstr = String::from("grid");
    for v in gm.values() {
        gstr += &format!(" {v}");
    }
    out.push(gstr);
    let sm = StringMap::of(&[("a", &1), ("b", &"2.5"), ("c", &true), ("d", &99999999999i64)]);
    out.push(format!(
        "smap {} {} {} {} {}",
        sm.get_int("a"),
        fb(sm.get_float("b")),
        sm.get_bool("c"),
        sm.get_long("d"),
        sm.get_int_or("zz", 4)
    ));
    out
}

#[test]
fn util_matches_java() {
    let out = run();
    let golden: Vec<&str> = include_str!("../../../oracle/golden/UtilOracle.txt").lines().collect();
    let mut failures = Vec::new();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        if a != b {
            failures.push(format!("line {}:\n rust: {}\n java: {}", i + 1, a, b));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(out.len(), golden.len());
}

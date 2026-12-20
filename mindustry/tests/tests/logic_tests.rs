// port of: Mindustry-160.8/tests/src/test/java/LogicTests.java

use arc_core::graphics::color::Color;
use arc_core::graphics::colors::Colors;
use arc_core::rt::throwable::try_catch;
use mindustry::logic::l_assembler::LAssembler;
use mindustry::logic::l_executor::LExecutor;
use mindustry::logic::l_statement::sanitize;
use mindustry::logic::l_var::LObj;
use mindustry_tests::launch_application;

/// Assembles and loads a small mlog program, mirroring the LogicBlock usage pattern.
/// `load(String code)`
fn load(code: &str) -> LExecutor {
    let mut exec = LExecutor::new();
    exec.privileged = true;
    exec.load(&LAssembler::assemble(code, true));
    exec
}

/// Runs a single `set result <value>` line and returns the decoded value assigned to `from`.
/// `setFromValue(String code)`
fn set_from_value(code: &str) -> Option<String> {
    let exec = load(code);
    assert!(!exec.instructions.is_empty(), "expected at least one instruction to be parsed from: {code}");
    let set = exec.instructions[0].as_set().unwrap_or_else(|| panic!("expected a set instruction from: {code}"));
    let v = set.from.borrow();
    match &v.objval {
        Some(LObj::Str(s)) => Some(s.to_string()),
        Some(_) => panic!("not a string"),
        None => None,
    }
}

/// `parsesStringEscapes(String name, String code, String expected)`
fn parses_string_escapes() {
    let cases: &[(&str, &str, &str)] = &[
        ("plain string has no escapes", "set result \"asdf\"", "asdf"),
        ("\\n decodes to a real newline character", "set result \"line1\\nline2\"", "line1\nline2"),
        ("\\\" decodes to a literal quote without ending the string", "set result \"the entity said \\\"hi\\\"\"", "the entity said \"hi\""),
        ("\\\\ decodes to a single literal backslash", "set result \"a\\\\b\"", "a\\b"),
        ("an escaped backslash immediately followed by a literal n must NOT collapse into a newline", "set result \"a\\\\nb\"", "a\\nb"),
        ("unrecognized escape sequences pass through as a literal backslash + character", "set result \"tab\\ttab\"", "tab\\ttab"),
        ("\\n, \\\" and \\\\ combined in a single string", "set result \"start\\nmid\\\"quoted\\\"\\\\end\"", "start\nmid\"quoted\"\\end"),
        ("empty quoted string", "set result \"\"", ""),
        ("escaped backslash sitting right before the closing quote", "set result \"end\\\\\"", "end\\"),
        ("\\u0041 decodes to the corresponding unicode character", "set result \"\\u0041\"", "A"),
        ("\\uf8ff decodes to the corresponding unicode character", "set result \"\\uf8ff\\uf8ff\"", "\u{f8ff}\u{f8ff}"),
        ("\\u escapes combined with other escapes in one string", "set result \"\\u0041\\n\\u0042\\\\end\"", "A\nB\\end"),
    ];
    for (name, code, expected) in cases {
        assert_eq!(Some(expected.to_string()), set_from_value(code), "{name}");
    }
}

/// `plainNumberIsNotTreatedAsAString()`
fn plain_number_is_not_treated_as_a_string() {
    let exec = load("set result 5");
    let set = exec.instructions[0].as_set().unwrap();
    let from = set.from.borrow();
    assert!(!from.isobj, "a bare number should not be stored as an object value");
    assert_eq!(5.0, from.numval);
}

/// `sanitizesInput(String name, String input, String expected)`
fn sanitizes_input() {
    let cases: &[(&str, &str, &str)] = &[
        ("a bare single quote character is invalid", "\"", "invalid"),
        ("a bare single semicolon is invalid", ";", "invalid"),
        ("a bare single space is invalid", " ", "invalid"),
        ("a single ordinary character passes through unchanged", "a", "a"),
        ("empty input gets converted to null", "", "null"),
        ("a plain already-quoted value is untouched", "\"hello\"", "\"hello\""),
        ("a unescaped quote at the end gets doubled", "\"hello\\\"", "\"hello\\\\\""),
        ("a bare, unescaped quote embedded inside a quoted value gets escaped", "\"a\"b\"", "\"a\\\"b\""),
        ("a literal backslash inside a quoted value gets escaped so it can't form an accidental escape", "\"C:\\Users\"", "\"C:\\\\Users\""),
        ("a real embedded newline inside a quoted value is turned into the \\n escape sequence", "\"line1\nline2\"", "\"line1\\nline2\""),
        ("bare quote + literal backslash + real newline combined inside one quoted value", "\"a\\b\"c\nd\"", "\"a\\\\b\\\"c\\nd\""),
        ("unquoted values get semicolons/spaces/quotes replaced instead of escaped", "hello world;test\"quote", "hello_worldstest'quote"),
        ("a raw newline in an unquoted value gets neutralized like a space", "a\nb\nc", "a_b_c"),
        ("a raw tab in an unquoted value gets neutralized like a space", "a\tb", "a_b"),
        ("a raw '#' in an unquoted value gets neutralized so it can't start a comment", "a#b", "a_b"),
        ("a lone newline character is invalid on its own, same as a lone space", "\n", "invalid"),
        ("a lone tab character is invalid on its own, same as a lone space", "\t", "invalid"),
        ("a lone '#' character is invalid on its own, same as a lone space", "#", "invalid"),
        ("a well-formed \\uXXXX escape inside a quoted value passes through untouched", "\"\\u0041\"", "\"\\u0041\""),
        ("\\uXXXX combined with other escapes inside a quoted value", "\"\\u0041\\n\\u0042\\\\end\"", "\"\\u0041\\n\\u0042\\\\end\""),
        ("a malformed \\u escape with too few digits still escapes the backslash instead of throwing", "\"\\u12\"", "\"\\\\u12\""),
        ("a malformed \\u escape with non-hex digits still escapes the backslash instead of throwing", "\"\\u12zz\"", "\"\\\\u12zz\""),
        ("a \\u escape truncated by the closing quote still escapes the backslash instead of throwing", "\"a\\u123\"", "\"a\\\\u123\""),
    ];
    for (name, input, expected) in cases {
        assert_eq!(*expected, sanitize(input), "{name}");
    }
}

/// `sanitizedQuotedValuesRoundTripThroughTheParser(String name, String userInput, String expectedDecoded)`
fn sanitized_quoted_values_round_trip_through_the_parser() {
    let cases: &[(&str, &str, &str)] = &[
        ("plain quoted value", "\"hello\"", "hello"),
        ("bare embedded quote round-trips to a literal quote", "\"a\"b\"", "a\"b"),
        ("literal backslash round-trips to a single backslash", "\"C:\\Users\"", "C:\\Users"),
        ("real embedded newline round-trips to a real newline", "\"line1\nline2\"", "line1\nline2"),
        ("newline typed as escape turns into real backslash", "\"a\\nb\\nc\"", "a\nb\nc"),
        //check intentional escapes
        ("bare quote + backslash + newline combined round-trip correctly together", "\"a\\b\"c\nd\"", "a\\b\"c\nd"),
        ("typing \\n by hand in a single-line field decodes to a real newline, not literal backslash+n", "\"a\\nb\\nc\"", "a\nb\nc"),
        ("typing \\\" by hand decodes to a literal embedded quote, not literal backslash+quote", "\"say \\\"hi\\\"\"", "say \"hi\""),
        //this case is a little unintuitive (two backslashes = one backslash, but so is one with nothing after it?)
        //I don't have any better ideas for handling this
        ("typing \\\\ by hand (two backslashes) decodes to a single literal backslash", "\"a\\\\b\"", "a\\b"),
        ("a lone backslash NOT forming a recognized escape still round-trips as itself, unaffected by the fix", "\"C:\\Users\"", "C:\\Users"),
        ("a trailing lone backslash right before the closing quote still round-trips as itself", "\"end\\\"", "end\\"),
    ];
    for (name, user_input, expected_decoded) in cases {
        let sanitized = sanitize(user_input);
        //sanity check: sanitize should have kept this as a quoted string value
        assert!(sanitized.len() >= 2 && sanitized.starts_with('"') && sanitized.ends_with('"'), "expected a quoted value, got: {sanitized} ({name})");

        let decoded = set_from_value(&format!("set result {sanitized}"));
        assert_eq!(Some(expected_decoded.to_string()), decoded, "{name}");

        //make sure read/write roundtrips it
        let statements = LAssembler::read(&format!("set result {sanitized}\n"), true);
        assert_eq!(format!("set result {sanitized}\n"), LAssembler::write(&statements), "{name}");
    }
}

/// Expected value of a `parseValCases` row: `None` = an object (null), `Some(x)` = a numeric constant.
fn parse_var_values() {
    let long_max = i64::MAX as f64;
    let long_min = i64::MIN as f64;
    let zeros100 = format!("0x{}", "0".repeat(100));
    let bin_zeros = format!("0b{}1", "0".repeat(70));
    let bin_max = format!("0b0{}", "1".repeat(63));
    let bin_min = format!("0b1{}", "0".repeat(63));
    let bin_ones = format!("0b{}", "1".repeat(64));
    let cases: Vec<(&str, String, Option<f64>)> = vec![
        ("parse null", "null".into(), None),
        //decimal
        ("decimal: zero", "0".into(), Some(0.0)),
        ("decimal: positive integer", "42".into(), Some(42.0)),
        ("decimal: negative integer", "-42".into(), Some(-42.0)),
        ("decimal: explicit plus sign", "+42".into(), Some(42.0)),
        ("decimal: fraction", "3.14".into(), Some(3.14)),
        ("decimal: negative fraction", "-3.14".into(), Some(-3.14)),
        ("decimal: leading dot", ".5".into(), Some(0.5)),
        ("decimal: large integer", "123456789012".into(), Some(123456789012.0)),
        ("decimal: scientific", "1e3".into(), Some(1000.0)),
        ("decimal: scientific negative exponent", "1.5e-2".into(), Some(0.015)),
        //hex
        ("hex: zero", "0x0".into(), Some(0.0)),
        ("hex: uppercase digits", "0xFF".into(), Some(255.0)),
        ("hex: lowercase digits", "0xff".into(), Some(255.0)),
        ("hex: mixed case", "0xDeadBeef".into(), Some(3735928559.0)),
        ("hex: explicit plus", "+0xFF".into(), Some(255.0)),
        ("hex: negative", "-0xFF".into(), Some(-255.0)),
        ("hex: many leading zeros aren't overflow", "0x0000000000000000000000FF".into(), Some(255.0)),
        ("hex: only zeros", zeros100, Some(0.0)),
        ("hex: Long.MAX_VALUE", "0x7FFFFFFFFFFFFFFF".into(), Some(long_max)),
        ("hex: Long.MIN_VALUE (0x8000...)", "0x8000000000000000".into(), Some(long_min)),
        ("hex: unsigned long max wraps to -1", "0xFFFFFFFFFFFFFFFF".into(), Some(-1.0)),
        ("hex: unsigned long max - 1 wraps to -2", "0xFFFFFFFFFFFFFFFE".into(), Some(-2.0)),
        ("hex: negated -1 wrap gives 1", "-0xFFFFFFFFFFFFFFFF".into(), Some(1.0)),
        ("hex: negative Long.MAX_VALUE", "-0x7FFFFFFFFFFFFFFF".into(), Some(-long_max)),
        //binary
        ("bin: zero", "0b0".into(), Some(0.0)),
        ("bin: one", "0b1".into(), Some(1.0)),
        ("bin: ten", "0b1010".into(), Some(10.0)),
        ("bin: explicit plus", "+0b1010".into(), Some(10.0)),
        ("bin: negative", "-0b1010".into(), Some(-10.0)),
        ("bin: many leading zeros aren't overflow", bin_zeros, Some(1.0)),
        ("bin: 63 ones is Long.MAX_VALUE", bin_max, Some(long_max)),
        ("bin: 1 followed by 63 zeros is Long.MIN_VALUE", bin_min, Some(long_min)),
        ("bin: 64 ones wraps to -1", bin_ones, Some(-1.0)),
    ];
    for (name, symbol, expected) in cases {
        let asm = LAssembler::new();
        let v = asm.var(&symbol);
        let v = v.borrow();
        match expected {
            Some(d) => {
                assert!(!v.isobj, "should be numeric: {symbol} ({name})");
                // (`assertEquals(d, v.numval, 0.00001f)`)
                assert!((d - v.numval).abs() <= 0.00001f32 as f64, "{name}: expected {d}, got {}", v.numval);
            }
            None => {
                assert!(v.isobj, "{name}");
                assert!(v.objval.is_none(), "{name}");
            }
        }
    }
}

/// Colors are packed into the bits of a (tiny, denormal) double, so they need an exact comparison.
/// `parseColorValues(String name, String symbol, double expected)`
fn parse_color_values() {
    let cases: Vec<(&str, &str, f64)> = vec![
        ("color: rgb white", "%ffffff", Color::to_double_bits_i(255, 255, 255, 255)),
        ("color: rgba", "%ff000080", Color::to_double_bits_i(255, 0, 0, 128)),
        ("color: named", "%[red]", Colors::get("red").unwrap().to_double_bits()),
    ];
    for (name, symbol, expected) in cases {
        let asm = LAssembler::new();
        let v = asm.var(symbol);
        let v = v.borrow();
        assert!(!v.isobj, "{name}");
        assert_eq!(expected, v.numval, "{name}");
    }
}

/// Anything here must NOT be parsed as a number (i.e. it becomes a plain variable name).
/// `parseInvalidNumbers(String symbol)`
fn parse_invalid_numbers() {
    let cases: Vec<String> = vec![
        //fail-fast: first char can't start a number
        "".into(),
        "abc".into(),
        "e10".into(),
        "NaN".into(),
        "Infinity".into(),
        //prefix with no digits
        "0x".into(),
        "0b".into(),
        "+0x".into(),
        "-0b".into(),
        //invalid digits
        "0xG".into(),
        "0x12G4".into(),
        "0b2".into(),
        "0b102".into(),
        "0x-1".into(),
        "0x1.5".into(),
        //overflow: more than 64 significant bits
        format!("0x1{}", "0".repeat(16)), //17 hex digits
        format!("-0x1{}", "0".repeat(16)),
        format!("0x{}", "F".repeat(17)),
        format!("0b1{}", "0".repeat(64)), //65 binary digits
        format!("0b{}", "1".repeat(65)),
        //malformed colors
        "%fff".into(),
        "%[nosuchcolor]".into(),
    ];
    for symbol in cases {
        let asm = LAssembler::new();
        let v = asm.var(&symbol);
        let v = v.borrow();
        assert!(v.isobj, "should not parse as a number: {symbol}");
        assert!(v.objval.is_none(), "{symbol}");
    }
}

/// unterminated / malformed string literals: these must fail loudly, never silently misparse
/// `unterminatedStringsThrow(String name, String code)`
fn unterminated_strings_throw() {
    let cases: &[(&str, &str)] = &[
        ("a trailing escaped quote is content, not a terminator, so the string is left unterminated", "set result \"asd\\\""),
        ("a dangling backslash at the absolute end of input has nothing to escape", "set result \"asd\\"),
        ("an escaped-quote-then-semicolon does not let the semicolon act as a statement separator inside the string", "set result \"asd\\\"; set bar 5"),
        ("a string missing its closing quote entirely", "set result \"asd"),
        ("a string that never closes before the line ends, with trailing content after it", "set result \"asd\nset bar 5"),
        ("a \\u escape with non-hex digits is rejected", "set result \"\\u12zz\""),
        ("a \\u escape with non-hex digits is rejected", "set result \"\\u1h23\""),
        ("a \\u escape with non-hex digits is rejected", "set result \"\\uhh23\""),
        ("a \\u escape truncated by the closing quote is rejected", "set result \"\\u12\""),
    ];
    for (name, code) in cases {
        assert!(try_catch(|| load(code)).is_err(), "expected a parse error from: {code} ({name})");
    }
}

/// `varWithProperlyQuotedEmptyString()`
fn var_with_properly_quoted_empty_string() {
    let asm = LAssembler::new();
    let v = asm.var("\"\"");
    let v = v.borrow();
    assert!(v.isobj);
    assert!(matches!(&v.objval, Some(LObj::Str(s)) if s.is_empty()));
}

/// `quoteInVariableNameThrows()`
fn quote_in_variable_name_throws() {
    //quotes mid-variable should not be allowed
    assert!(try_catch(|| load("set result abc\"def")).is_err());
}

/// `quoteAtEndOfVariableNameThrows()`
fn quote_at_end_of_variable_name_throws() {
    //ditto
    assert!(try_catch(|| load("set result abcdef\"")).is_err());
}

/// `crlfAfterUnquotedTokenDoesNotCorruptTheToken()`
fn crlf_after_unquoted_token_does_not_corrupt_the_token() {
    let exec = load("set a bar\r\nset b bar\n");
    let first = exec.instructions[0].as_set().unwrap();
    let second = exec.instructions[1].as_set().unwrap();
    assert!(std::rc::Rc::ptr_eq(&first.from, &second.from), "a CRLF-terminated reference to 'bar' must resolve to the same variable as an LF-terminated one");
}

/// `crlfAfterQuotedStringParsesCleanly()`
fn crlf_after_quoted_string_parses_cleanly() {
    assert_eq!(Some("bar".to_string()), set_from_value("set result \"bar\"\r\n"));
}

/// `loneCarriageReturnActsAsALineEnding()`
fn lone_carriage_return_acts_as_a_line_ending() {
    //old-style Mac ('\r'-only) line endings are normalized the same way as CRLF.
    let exec = load("set result 1\rset result2 2\r");
    assert_eq!(2, exec.instructions.len(), "expected two separate statements, split on the lone '\\r'");
}

/// `crlfLabelsResolveToTheSameJumpLocationAsLfLabels()`
fn crlf_labels_resolve_to_the_same_jump_location_as_lf_labels() {
    assert!(try_catch(|| load("loop:\r\njump loop always\r\n")).is_ok());
}

#[test]
fn logic_tests() {
    // @BeforeAll init()
    launch_application(true);

    parses_string_escapes();
    plain_number_is_not_treated_as_a_string();
    sanitizes_input();
    sanitized_quoted_values_round_trip_through_the_parser();
    parse_var_values();
    parse_color_values();
    parse_invalid_numbers();
    unterminated_strings_throw();
    var_with_properly_quoted_empty_string();
    quote_in_variable_name_throws();
    quote_at_end_of_variable_name_throws();
    crlf_after_unquoted_token_does_not_corrupt_the_token();
    crlf_after_quoted_string_parses_cleanly();
    lone_carriage_return_acts_as_a_line_ending();
    crlf_labels_resolve_to_the_same_jump_location_as_lf_labels();
}

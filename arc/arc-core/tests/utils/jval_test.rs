// port of: Arc-160.8/arc-core/test/utils/JvalTest.java
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_writer::OutputType;
use arc_core::util::serialization::jval::{Jformat, Jtype, Jval};

/// `assertEquals(expected, actual)` and `assertEquals(expected, actual, delta)`.
macro_rules! assert_equals {
    ($e:expr, $a:expr $(,)?) => {
        assert_eq!($e, $a)
    };
    ($e:expr, $a:expr, $d:expr $(,)?) => {{
        let (e, a, d) = ($e as f64, $a as f64, $d as f64);
        assert!((e - a).abs() <= d, "expected {e} but was {a}");
    }};
}

#[test]
fn parse_exponential() {
    let val = Jval::read("{a: 1e-4, b: 1e92}");
    assert_equals!(1e-4, val.get_double("a", 0.0), 0.00001);
    assert_equals!(1e92, val.get_double("b", 0.0), 0.00001);
}

#[test]
fn parse_unquoted_string_array() {
    let val = Jval::read("{\nkey: [result, result2]\n}");
    assert_equals!("result", val.get("key").unwrap().as_array().get(0).as_string());
    assert_equals!("result2", val.get("key").unwrap().as_array().get(1).as_string());
}

#[test]
fn parse_unquoted_comma() {
    //unlike the official spec, this JVal implementation discards commas in unquoted strings
    let val = Jval::read("[\nO, T,\n]");

    assert_equals!("O", val.as_array().get(0).as_string());
    assert_equals!("T", val.as_array().get(1).as_string());

    let comma = Jval::read("it: it,");

    assert_equals!("it", comma.get_string("it"));
}

#[test]
fn parse_unquoted_string() {
    let val = Jval::read("name: Molten Silver\ndescription: Imagine silver, but not solid at all.\ntemperature: 0.9,//comment\nviscosity: 0.8\neffect: melting\ncolor: a4a2bd\nempty: \"\"");

    assert_equals!("Imagine silver, but not solid at all.", val.get_string("description"));
    assert_equals!(0.8, val.get_float("viscosity", 0.0), 0.0001);
    assert_equals!("", val.get_string_or("empty", "not empty").unwrap());
}

#[test]
fn parse_with_comma() {
    let val = Jval::read("name: always,");

    assert_equals!(Jtype::string, val.get("name").unwrap().get_type());
    assert_equals!("always", val.get_string("name"));
}

#[test]
fn parse_json() {
    //taken from hjson site
    let val = Jval::read("\n\n  // Live demo.\n  // Type either into the Hjson or JSON input\n  // to convert to the other format.\n  // Reload to reset.\n\n  # comments are useful\n  # specify rate in requests/second\n  \"rate\": 1000\n\n  // maybe you prefer js style comments\n  /* or if you feel old fashioned */\n\n  # key names do not need to be placed in quotes\n  key: \"value\"\n\n  # you don't need quotes for strings\n  text: comma, no quotes!\n\n  # note that for quoteless strings everything up\n  # to the next line is part of the string!\n\n  # commas are optional\n  commas:\n  {\n    one: 1//comment\n    two: 2\n  }\n\n  # trailing commas are allowed\n  trailing:\n  {\n    one: 1,//comment\n    two: 2,\n  }\n\n  # multiline string\n  haiku:\n    '''\n    aba1111111111111111111111111111111111basb\n    ddddddddddddd1111111dyfh3289gh2goui3ho3hgohjgo3hghddddddddddddddddddddddddddddddddddddddddd\n    eeeeeeeeeeeeeeesehshhhsher5hysghyr5yherd5yhg5edhy5syhedyhedyhedyhesdyhgeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeekkkkkllllbvbbbcbZzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\n    '''\n\n  # Obviously you can always use standard JSON syntax as well:\n  favNumbers: [ 1, 2, 3, 6, 42 ]\n\n  ");

    let expected = "{\"rate\":1000,\"key\":\"value\",\"text\":\"comma, no quotes!\",\"commas\":{\"one\":1,\"two\":2},\"trailing\":{\"one\":1,\"two\":2},\"haiku\":\"aba1111111111111111111111111111111111basb\\nddddddddddddd1111111dyfh3289gh2goui3ho3hgohjgo3hghddddddddddddddddddddddddddddddddddddddddd\\neeeeeeeeeeeeeeesehshhhsher5hysghyr5yherd5yhg5edhy5syhedyhedyhedyhesdyhgeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeekkkkkllllbvbbbcbZzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\",\"favNumbers\":[1,2,3,6,42]}";

    assert_equals!(expected, val.to_string_format(Jformat::plain));
}

#[test]
fn parse_tricky_key_names() {
    let val = Jval::read(
    "\"key with spaces\": spaced key\n\"key.with.dots\": dotted key\n\"123numericKey\": value\nunquoted_key: regular value"
    );

    assert_equals!("spaced key", val.get_string("key with spaces"));
    assert_equals!("dotted key", val.get_string("key.with.dots"));
    assert_equals!("value", val.get_string("123numericKey"));
    assert_equals!("regular value", val.get_string("unquoted_key"));
}

#[test]
fn parse_comments_in_tricky_places() {
    let val = Jval::read(
    "// Header comment\n# Hash comment\n/* Block comment */\nitem: value // inline JS comment\nitem2: value2 # inline Hash comment\narray: [\n  /* block in array */ 1,\n  2 // inline in array\n]"
    );

    assert_equals!("value", val.get_string("item"));
    assert_equals!("value2", val.get_string("item2"));
    assert_equals!(1, val.get("array").unwrap().as_array().get(0).as_int());
    assert_equals!(2, val.get("array").unwrap().as_array().get(1).as_int());
}

#[test]
fn parse_edge_cases_and_literal_types() {
    let val = Jval::read(
    "boolTrue: true\nboolFalse: false\nnullVal: null\nstringTrue: \"true\"\nstringNumber: \"12345\"\nnegativeNum: -987.654\nzeroNum: 0"
    );

    assert!(val.get("boolTrue").unwrap().as_bool());
    assert!(!val.get("boolFalse").unwrap().as_bool());
    assert!(val.get("nullVal").unwrap().is_null());
    assert_equals!(Jtype::string, val.get("stringTrue").unwrap().get_type());
    assert_equals!(Jtype::string, val.get("stringNumber").unwrap().get_type());
    assert_equals!(-987.654, val.get_float("negativeNum", 0.0), 0.001);
    assert_equals!(0, val.get_int("zeroNum", -1));
}

#[test]
fn parse_empty_containers_and_whitespace() {
    let val = Jval::read(
    "emptyObj: {}\nemptyArr: []\ncommentObj: {\n  // empty\n}\ncommentArr: [\n  # empty\n]"
    );

    assert_equals!(0, val.get("emptyObj").unwrap().as_object().size());
    assert_equals!(0, val.get("emptyArr").unwrap().as_array().size());
    assert_equals!(0, val.get("commentObj").unwrap().as_object().size());
    assert_equals!(0, val.get("commentArr").unwrap().as_array().size());
}

#[test]
fn parse_unicode_escapes() {
    let val = Jval::read(
    "smiley: \"\\u263A\"\ncombined: \"caf\\u00e9\"\nemoji: \"\\ud83d\\ude00\"\n"
    );

    assert_equals!("☺", val.get_string("smiley"));
    assert_equals!("café", val.get_string("combined"));
    assert_equals!("😀", val.get_string("emoji"));
}

#[test]
fn parse_exponential_and_large_numbers() {
    let val = Jval::read(
    "sci1: 1.5e10\nsci2: 2E-5\nsci3: 1e+3\nmaxLong: 9223372036854775807\nminLong: -9223372036854775808\noverflow: 99999999999999999999\ntiny: 0.0000001\n"
    );

    assert_equals!(1.5e10, val.get_double("sci1", 0.0), 0.001);
    assert_equals!(2E-5, val.get_double("sci2", 0.0), 1e-10);
    assert_equals!(1000.0, val.get_double("sci3", 0.0), 0.001);
    assert_equals!(9223372036854775807, val.get("maxLong").unwrap().as_long());
    assert_equals!(i64::MIN, val.get("minLong").unwrap().as_long());
    assert_equals!(1.0E20, val.get_double("overflow", 0.0), 1e15); // too big for long, falls back to double
    assert_equals!(0.0000001, val.get_double("tiny", 0.0), 1e-12);
}

#[test]
fn parse_number_formats_that_look_tricky() {
    let val = Jval::read(
    "leadingZero: 0123\njustDot: .5\ntrailingDot: 5.\nplusSign: +5\nnotANumber: 5-5\nversionString: 1.2.3\nnegZero: -0\nonlyMinus: -\n"
    );

    assert_equals!(Jtype::string, val.get("leadingZero").unwrap().get_type());
    assert_equals!("0123", val.get_string("leadingZero"));
    assert_equals!(".5", val.get_string("justDot"));
    assert_equals!("5.", val.get_string("trailingDot"));
    assert_equals!("+5", val.get_string("plusSign"));
    assert_equals!("5-5", val.get_string("notANumber"));
    assert_equals!("1.2.3", val.get_string("versionString"));
    assert_equals!(0, val.get("negZero").unwrap().as_int());
    assert_equals!("-", val.get_string("onlyMinus"));
}

#[test]
fn parse_boolean_and_null_lookalikes() {
    let val = Jval::read(
    "truthy: trueish\nfalsey: falsely\nnully: nullable\nexactTrue: true\nexactFalse: false\nexactNull: null\n"
    );

    assert_equals!(Jtype::string, val.get("truthy").unwrap().get_type());
    assert_equals!("trueish", val.get_string("truthy"));
    assert_equals!("falsely", val.get_string("falsey"));
    assert_equals!("nullable", val.get_string("nully"));
    assert!(val.get("exactTrue").unwrap().as_bool());
    assert!(!val.get("exactFalse").unwrap().as_bool());
    assert!(val.get("exactNull").unwrap().is_null());
}

#[test]
fn parse_escaped_characters_in_strings() {
    let val = Jval::read(
    "escaped: \"line1\\nline2\\ttabbed\"\nbackslash: \"C:\\\\Users\\\\test\"\nquotes: \"It said \\\"hi\\\"\"\n"
    );

    assert_equals!("line1\nline2\ttabbed", val.get_string("escaped"));
    assert_equals!("C:\\Users\\test", val.get_string("backslash"));
    assert_equals!("It said \"hi\"", val.get_string("quotes"));
}

#[test]
fn parse_single_line_triple_quote_string() {
    let val = Jval::read(
    "note: '''single line note'''\n"
    );

    assert_equals!("single line note", val.get_string("note"));
}

#[test]
fn parse_arrays_with_mixed_quoteless_and_quoted() {
    let val = Jval::read(
    "items: [\n  bare word,\n  \"quoted string\",\n  42,\n  true,\n  null\n]\n"
    );

    assert_equals!("bare word", val.get("items").unwrap().as_array().get(0).as_string());
    assert_equals!("quoted string", val.get("items").unwrap().as_array().get(1).as_string());
    assert_equals!(42, val.get("items").unwrap().as_array().get(2).as_int());
    assert!(val.get("items").unwrap().as_array().get(3).as_bool());
    assert!(val.get("items").unwrap().as_array().get(4).is_null());
}

#[test]
fn parse_nested_objects_and_arrays() {
    let val = Jval::read(
    "outer: {\n  inner: {\n    deep: value\n  }\n  list: [1, 2, [3, 4]]\n}\n"
    );

    assert_equals!("value", val.get("outer").unwrap().get("inner").unwrap().get_string("deep"));
    assert_equals!(4, val.get("outer").unwrap().get("list").unwrap().as_array().get(2).as_array().get(1).as_int());
}

#[test]
fn parse_empty_containers_and_strings() {
    let val = Jval::read(
    "emptyObj: {}\nemptyArr: []\nemptyString: \"\"\n"
    );

    assert_equals!(Jtype::object, val.get("emptyObj").unwrap().get_type());
    assert_equals!(Jtype::array, val.get("emptyArr").unwrap().get_type());
    assert_equals!(0, val.get("emptyArr").unwrap().as_array().size());
    assert_equals!("", val.get_string("emptyString"));
}

#[test]
fn parse_key_names_edge_cases() {
    let val = Jval::read(
    "\"\": emptyKeyName\n_underscore_key: value1\nkey-with-dashes: value2\nkey123: value3\ncafé: value4\n日本語: japanese value\n"
    );

    assert_equals!("emptyKeyName", val.get_string(""));
    assert_equals!("value1", val.get_string("_underscore_key"));
    assert_equals!("value2", val.get_string("key-with-dashes"));
    assert_equals!("value3", val.get_string("key123"));
    assert_equals!("value4", val.get_string("café"));
    assert_equals!("japanese value", val.get_string("日本語"));
}

#[test]
fn parse_trailing_commas_and_no_trailing_newline() {
    let val = Jval::read(
    "a: 1,\nb: two,\nnoNewlineAtEnd: last value without newline"
    );

    assert_equals!(1, val.get_int("a", -1));
    assert_equals!("two", val.get_string("b"));
    assert_equals!("last value without newline", val.get_string("noNewlineAtEnd"));
}

#[test]
fn parse_quoteless_strings_with_internal_whitespace() {
    let val = Jval::read(
    "spaced:   value   with   spaces   \nsingle: word\n"
    );

    assert_equals!("value   with   spaces", val.get_string("spaced"));
    assert_equals!("word", val.get_string("single"));
}

#[test]
fn parse_long_rules() {
    let str = "{teams:{0:{protectCores:false,checkPlacement:false},1:{},2:{infiniteResources:true},3:{infiniteResources:true},4:{},5:{},6:{},7:{},8:{},9:{},10:{},11:{},12:{},13:{},14:{},15:{},16:{},17:{},18:{},19:{},20:{},21:{},22:{},23:{},24:{},25:{},26:{},27:{},28:{},29:{},30:{},31:{},32:{},33:{},34:{},35:{},36:{},37:{},38:{},39:{},40:{},41:{},42:{},43:{},44:{},45:{},46:{},47:{},48:{},49:{},50:{},51:{},52:{},53:{},54:{},55:{},56:{},57:{},58:{},59:{},60:{},61:{},62:{},63:{},64:{},65:{},66:{},67:{},68:{},69:{},70:{},71:{},72:{},73:{},74:{},75:{},76:{},77:{},78:{},79:{},80:{},81:{},82:{},83:{},84:{},85:{},86:{},87:{},88:{},89:{},90:{},91:{},92:{},93:{},94:{},95:{},96:{},97:{},98:{},99:{},100:{},101:{},102:{},103:{},104:{},105:{},106:{},107:{},108:{},109:{},110:{},111:{},112:{},113:{},114:{},115:{},116:{},117:{},118:{},119:{},120:{},121:{},122:{},123:{},124:{},125:{},126:{},127:{},128:{},129:{},130:{},131:{},132:{},133:{},134:{},135:{},136:{},137:{},138:{},139:{},140:{},141:{},142:{},143:{},144:{},145:{},146:{},147:{},148:{},149:{},150:{},151:{},152:{},153:{},154:{},155:{},156:{},157:{},158:{},159:{},160:{},161:{},162:{},163:{},164:{},165:{},166:{},167:{},168:{},169:{},170:{},171:{},172:{},173:{},174:{},175:{},176:{},177:{},178:{},179:{},180:{},181:{},182:{},183:{},184:{},185:{},186:{},187:{},188:{},189:{},190:{},191:{},192:{},193:{},194:{},195:{},196:{},197:{},198:{},199:{},200:{},201:{},202:{},203:{},204:{},205:{},206:{},207:{},208:{},209:{},210:{},211:{},212:{},213:{},214:{},215:{},216:{},217:{},218:{},219:{},220:{},221:{},222:{},223:{},224:{},225:{},226:{},227:{},228:{},229:{},230:{},231:{},232:{},233:{},234:{},235:{},236:{},237:{},238:{},239:{},240:{},241:{},242:{},243:{},244:{},245:{},246:{},247:{},248:{},249:{},250:{},251:{},252:{},253:{},254:{},255:{}},waveSending:false,airUseSpawns:true,wavesSpawnAtCores:false,attackMode:true,reactorExplosions:false,fire:false,logicUnitBuild:false,enemyCoreBuildRadius:80,onlyDepositCore:true,coreDestroyClear:true,hideBannedBlocks:true,dropZoneRadius:64,waveSpacing:18000,initialWaveSpacing:36000,attributes:{},spawns:[{type:arkyid,spacing:4,max:1000,scaling:0.5,shields:1000,shieldScaling:500,amount:2,effect:none,team:3},{type:locus,max:350,scaling:0.2857143,shields:150,shieldScaling:250,amount:20,effect:none,team:3},{type:precept,max:120,scaling:0.5,shields:300,shieldScaling:400,amount:10,effect:none,team:3},{type:vanquish,max:60,scaling:1.25,amount:5,effect:none,team:3},{type:conquer,begin:5,end:19,max:60,scaling:0.8,shields:3000,shieldScaling:800,amount:4,effect:none,team:3},{type:quell,begin:5,max:80,scaling:0.33333334,shields:300,shieldScaling:200,amount:2,effect:overdrive,team:3},{type:conquer,begin:14,max:60,scaling:0.6666667,shields:6000,shieldScaling:1000,amount:10,effect:shielded,team:3},{type:disrupt,begin:17,spacing:3,scaling:1.4285715,shields:1000,shieldScaling:300,amount:6,effect:overclock,team:3},{type:reign,begin:39,end:40,max:1,effect:boss,team:3}],loadout:[{item:graphite,amount:300},{item:silicon,amount:300},{item:beryllium,amount:1000},{item:tungsten,amount:160}],bannedBlocks:{values:[diode,pulverizer,inverted-sorter,mechanical-drill,overflow-gate,pulse-conduit,titanium-wall-large,junction,payload-conveyor,spore-press,meltdown,ripple,core-foundation,overdrive-dome,overdrive-projector,mass-driver,scrap-wall-large,plastanium-wall,repair-point,surge-smelter,multi-press,switch,solar-panel-large,message,hail,tile-logic-display,illuminator,kiln,unloader,liquid-container,thorium-reactor,battery,mechanical-pump,scrap-wall-huge,router,tsunami,underflow-gate,ground-factory,additive-reconstructor,hyper-processor,air-factory,graphite-press,plastanium-wall-large,door,logic-processor,cryofluid-mixer,repair-turret,scrap-wall-gigantic,swarmer,surge-tower,memory-cell,scorch,armored-conveyor,phase-wall-large,bridge-conveyor,blast-drill,blast-mixer,parallax,conduit,impulse-pump,phase-wall,phase-weaver,payload-router,titanium-wall,mend-projector,separator,rotary-pump,logic-display,salvo,titanium-conveyor,advanced-launch-pad,launch-pad,blast-door,segment,battery-large,steam-generator,shock-mine,large-logic-display,thruster,pneumatic-drill,core-shard,liquid-junction,rtg-generator,force-projector,scrap-wall,tetrative-reconstructor,plastanium-compressor,fuse,multiplicative-reconstructor,vault,thorium-wall,naval-factory,plastanium-conveyor,exponential-reconstructor,impact-reactor,copper-wall,scatter,differential-generator,laser-drill,copper-wall-large,memory-bank,cultivator,landing-pad,spectre,thermal-generator,liquid-router,core-nucleus,arc,pyratite-mixer,power-node-large,container,phase-conveyor,oil-extractor,coal-centrifuge,silicon-crucible,wave,distributor,duo,cyclone,combustion-generator,melter,sorter,disassembler,conveyor,surge-wall,plated-conduit,phase-conduit,interplanetary-accelerator,surge-wall-large,mender,bridge-conduit,power-node,solar-panel,micro-processor,water-extractor,liquid-tank,silicon-smelter,thorium-wall-large]},objectives:[],fog:true,lighting:true,ambientLight:6200005b,waveTeam:3,planet:sun}";
    let val = Jval::read(str);
    assert_equals!("sun", val.get_string("planet"));

    assert_equals!(JsonReader::new().parse(str).to_json(OutputType::minimal).unwrap(), val.to_string_format(Jformat::minimal));
}

#[test]
fn parse_long_rules2() {
    let val = Jval::read("{fog:true,planet:sun}");
    assert_equals!("sun", val.get_string("planet"));
}

//! Oracle for StructProcess (golden: oracle/golden/StructOracle.txt, from the Java-generated mindustry.gen structs):
//! the Rust generator runs on tests/fixtures/structs.rs, its output is kept in tests/gen/structs.rs (kept current by
//! tests/struct_snapshot.rs) and exercised here with the same values as the Java oracle.
#[allow(dead_code)]
mod gen_ {
    include!("gen/structs.rs");
}
use gen_::*;

const GOLDEN: &str = include_str!("../../../oracle/golden/StructOracle.txt");

const INTS: [i32; 8] = [0, 1, -1, 5, 1000, 123456789, i32::MIN, i32::MAX];
const FLOATS: [u32; 9] = [0, 0x80000000, 0x3fc00000, 0xc0100000, 0x7fc00000, 0x7fc00001, 0x7f800000, 0xff800000, 1];

trait Val: Copy {
    fn val(i: usize) -> Self;
    fn count() -> usize {
        INTS.len()
    }
    fn fmt(self) -> String;
}

impl Val for i32 {
    fn val(i: usize) -> Self {
        INTS[i % INTS.len()]
    }
    fn fmt(self) -> String {
        self.to_string()
    }
}

impl Val for i16 {
    fn val(i: usize) -> Self {
        INTS[i % INTS.len()] as i16
    }
    fn fmt(self) -> String {
        self.to_string()
    }
}

impl Val for i8 {
    fn val(i: usize) -> Self {
        INTS[i % INTS.len()] as i8
    }
    fn fmt(self) -> String {
        self.to_string()
    }
}

impl Val for bool {
    fn val(i: usize) -> Self {
        !i.is_multiple_of(3)
    }
    fn count() -> usize {
        2
    }
    fn fmt(self) -> String {
        self.to_string()
    }
}

impl Val for f32 {
    fn val(i: usize) -> Self {
        f32::from_bits(FLOATS[i % FLOATS.len()])
    }
    fn count() -> usize {
        FLOATS.len()
    }
    fn fmt(self) -> String {
        format!("f{:x}", self.to_bits())
    }
}

macro_rules! check {
    ($out:ident, $name:ident, [$($f:ident $set:ident $mask:ident : $t:ty),*]) => {{
        let name = stringify!($name);
        let fields: Vec<&str> = vec![$(stringify!($f).trim_start_matches("r#")),*];
        let java: Vec<String> = fields.iter().map(|f| {
            let mut s = String::new();
            let mut up = false;
            for c in f.chars() { if c == '_' { up = true } else if up { s.extend(c.to_uppercase()); up = false } else { s.push(c) } }
            s
        }).collect();
        let masks = vec![$($name::$mask.to_string()),*];
        for (i, m) in masks.iter().enumerate() {
            $out.push(format!("{name} mask {} {m}", java[i]));
        }
        let mut base = None;
        for row in 0..8usize {
            let mut _i = 0usize;
            let v = $name::get($({ let x = <$t as Val>::val(row + _i * 3); _i += 1; x }),*);
            if row == 0 { base = Some(v); }
            let mut line = format!("{name} get {row} {v}");
            $( line.push(' '); line.push_str(&Val::fmt($name::$f(v))); )*
            $out.push(line);
        }
        let base = base.unwrap();
        let mut _fi = 0usize;
        $(
            for k in 0..<$t as Val>::count() {
                let nv = $name::$set(base, <$t as Val>::val(k));
                $out.push(format!("{name} set {} {k} {nv} {}", java[_fi], Val::fmt($name::$f(nv))));
            }
            _fi += 1;
        )*
    }};
}

#[test]
fn structs_match_java() {
    let mut out: Vec<String> = Vec::new();
    check!(out, FieldIndex, [pos set_pos bitMaskPos: i32, cost_id set_cost_id bitMaskCostId: i32, team set_team bitMaskTeam: i32]);
    check!(out, IntraEdge, [dir set_dir bitMaskDir: i32, portal set_portal bitMaskPortal: i32, cost set_cost bitMaskCost: f32]);
    check!(out, NodeIndex, [cluster set_cluster bitMaskCluster: i32, dir set_dir bitMaskDir: i32, portal set_portal bitMaskPortal: i32]);
    check!(out, PathTile, [health set_health bitMaskHealth: i32, team set_team bitMaskTeam: i32, solid set_solid bitMaskSolid: bool,
        liquid set_liquid bitMaskLiquid: bool, leg_solid set_leg_solid bitMaskLegSolid: bool, near_liquid set_near_liquid bitMaskNearLiquid: bool,
        near_ground set_near_ground bitMaskNearGround: bool, near_solid set_near_solid bitMaskNearSolid: bool,
        near_leg_solid set_near_leg_solid bitMaskNearLegSolid: bool, deep set_deep bitMaskDeep: bool, damages set_damages bitMaskDamages: bool,
        all_deep set_all_deep bitMaskAllDeep: bool, near_deep set_near_deep bitMaskNearDeep: bool, team_passable set_team_passable bitMaskTeamPassable: bool]);
    check!(out, TileOp, [x set_x bitMaskX: i32, y set_y bitMaskY: i32, r#type set_type bitMaskType: i32, value set_value bitMaskValue: i32]);
    check!(out, TileOpData, [data set_data bitMaskData: i8, floor_data set_floor_data bitMaskFloorData: i8, overlay_data set_overlay_data bitMaskOverlayData: i8]);
    check!(out, Indicator, [pos set_pos bitMaskPos: i32, time set_time bitMaskTime: f32]);
    check!(out, FogEvent, [x set_x bitMaskX: i32, y set_y bitMaskY: i32, radius set_radius bitMaskRadius: i32, team set_team bitMaskTeam: i32]);
    check!(out, PackTile, [block set_block bitMaskBlock: i16, floor set_floor bitMaskFloor: i16, overlay set_overlay bitMaskOverlay: i16]);
    check!(out, BufferItem, [item set_item bitMaskItem: i16, time set_time bitMaskTime: f32]);
    check!(out, BufferItemLegacy, [item set_item bitMaskItem: i8, time set_time bitMaskTime: f32]);
    check!(out, TimeItem, [data set_data bitMaskData: i16, item set_item bitMaskItem: i16, time set_time bitMaskTime: f32]);
    check!(out, PackedTileData, [extra_data set_extra_data bitMaskExtraData: i32, data set_data bitMaskData: i8,
        floor_data set_floor_data bitMaskFloorData: i8, overlay_data set_overlay_data bitMaskOverlayData: i8]);
    check!(out, CharOverlayData, [character set_character bitMaskCharacter: i8, rotation set_rotation bitMaskRotation: i8]);
    check!(out, TiledState, [x set_x bitMaskX: i32, y set_y bitMaskY: i32, size set_size bitMaskSize: i32, changes set_changes bitMaskChanges: i32]);
    check!(out, DisplayCmd, [r#type set_type bitMaskType: i32, x set_x bitMaskX: i32, y set_y bitMaskY: i32, p1 set_p1 bitMaskP1: i32,
        p2 set_p2 bitMaskP2: i32, p3 set_p3 bitMaskP3: i32, p4 set_p4 bitMaskP4: i32]);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}

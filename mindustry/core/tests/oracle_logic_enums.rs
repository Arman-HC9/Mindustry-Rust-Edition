//! Oracle for the small logic enums (golden: oracle/golden/LogicEnumsOracle.txt).
use arc_core::rt::java::JavaEnum;
use mindustry::logic::cutscene_action::CutsceneAction;
use mindustry::logic::fetch_type::FetchType;
use mindustry::logic::l_locate::LLocate;
use mindustry::logic::l_marker_control::LMarkerControl;
use mindustry::logic::l_unit_control::LUnitControl;
use mindustry::logic::logic_rule::LogicRule;
use mindustry::logic::message_type::MessageType;
use mindustry::logic::query_shape::QueryShape;
use mindustry::logic::query_type::QueryType;
use mindustry::logic::tile_layer::TileLayer;

const GOLDEN: &str = include_str!("../../../oracle/golden/LogicEnumsOracle.txt");

fn p<T: JavaEnum + std::fmt::Display>(class: &str, vals: &[T]) -> String {
    let mut s = class.to_string();
    for v in vals {
        s.push_str(&format!(" {}:{}", v.ordinal(), v));
    }
    s
}

#[test]
fn oracle_logic_enums() {
    let mut out = vec![
        p("FetchType", FetchType::ALL),
        p("QueryType", QueryType::ALL),
        p("QueryShape", QueryShape::ALL),
        p("MessageType", MessageType::ALL),
        p("TileLayer", TileLayer::ALL),
        p("CutsceneAction", CutsceneAction::ALL),
        p("LLocate", LLocate::ALL),
        p("LMarkerControl", LMarkerControl::ALL),
        p("LUnitControl", LUnitControl::ALL),
        p("LogicRule", LogicRule::ALL),
    ];
    for c in LMarkerControl::all {
        out.push(format!("{} {}", c.name(), c.params().join(",")));
    }
    for c in LUnitControl::all {
        out.push(format!("{} {}", c.name(), c.params().join(",")));
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}

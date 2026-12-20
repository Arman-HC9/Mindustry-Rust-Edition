#![allow(clippy::field_reassign_with_default)]
//! MapObjectives / MapMarkers: JSON round trip of objectives (with parents), marker list bookkeeping and UBJSON save format.
use arc_core::core::Core;
use arc_core::rt::jio::{ByteArrayInputStream, ByteArrayOutputStream, DataInputStream, DataOutputStream};
use arc_core::rt::reflect::{FromValue, ToValue, Value};
use arc_core::settings::Settings;
use mindustry::content::items::Items;
use mindustry::core::content_loader::ContentLoader;
use mindustry::game::map_objectives::*;
use mindustry::game::rules::Rules;
use mindustry::io::json_io::JsonIO;
use mindustry::logic::l_marker_control::LMarkerControl;
use mindustry::vars::Vars;

#[test]
fn map_objectives_round_trip() {
    Vars::set_headless(true);
    Core::set_files(std::sync::Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    arc_core::rt::jfile::add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets").to_string());
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    Vars::set_logic_vars(mindustry::logic::global_vars::GlobalVars::new());
    ContentLoader::create_base_content();
    Vars::content().init();
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Vars::init_state();

    // objectives with a parent link
    let a = ItemObjective { item: Items::lead(), amount: 7, ..Default::default() }.into_obj();
    let b = TimerObjective { text: Some("hello".into()), duration: 120.0, ..Default::default() }.into_obj();
    with_objective(&b, |o| o.parents_mut().push(a.clone()));
    let mut rules = Rules::default();
    rules.objectives = MapObjectives::with_all(vec![a.clone(), b.clone()]);
    let json = JsonIO::write(&rules.to_value());
    assert!(json.contains("objectives:[{class:Item,"), "{json}");
    let back = Rules::from_value(&JsonIO::read(<Rules as arc_core::rt::reflect::ClassOf>::CLASS, &json));
    assert_eq!(back.objectives.all.len(), 2);
    assert_eq!(with_objective(&back.objectives.all[0], |o| o.java_to_string()).unwrap(), "item: lead x7");
    assert_eq!(with_objective(&back.objectives.all[1], |o| o.java_to_string()).unwrap(), "timer: 120.0");
    assert_eq!(with_objective(&back.objectives.all[1], |o| o.parents().len()).unwrap(), 1);
    assert_eq!(JsonIO::write(&back.to_value()), json);

    // markers
    let m = MapObjectives::new_marker("shape").unwrap();
    control_marker(&m, LMarkerControl::pos, 3.0, 4.0, 0.0);
    control_marker(&m, LMarkerControl::radius, 12.0, f64::NAN, f64::NAN);
    let t = MapObjectives::new_marker("text").unwrap();
    t.borrow_mut().downcast_mut::<TextMarker>().unwrap().minimap = 1;
    let st = Vars::state();
    st.markers.add(5, Some(m.clone()));
    st.markers.add(9, Some(t.clone()));
    assert_eq!(st.markers.world_markers.size(), 2);
    assert_eq!(st.markers.map_markers.size(), 1);
    st.markers.remove(5);
    assert_eq!(st.markers.world_markers.size(), 1);
    st.markers.add(5, Some(m.clone()));

    let mut out = DataOutputStream::new(ByteArrayOutputStream::new());
    Vars::state().markers.write(&mut out).unwrap();
    let bytes = out.into_inner().to_byte_array();
    let mut fresh = mindustry::game::map_markers::MapMarkers::new();
    fresh.read(&mut DataInputStream::new(ByteArrayInputStream::new(bytes.clone()))).unwrap();
    assert_eq!(fresh.size(), 2);
    assert_eq!(fresh.world_markers.size(), 2);
    assert_eq!(fresh.map_markers.size(), 1);
    let mut out2 = DataOutputStream::new(ByteArrayOutputStream::new());
    fresh.write(&mut out2).unwrap();
    assert_eq!(out2.into_inner().to_byte_array().len(), bytes.len());
    let _ = Value::Null;
}

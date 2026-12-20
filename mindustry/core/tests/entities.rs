//! Generated entities (EntityProcess): groups, merged update, removal, pooling, mapping, child components.
use std::rc::Rc;

use arc_core::util::time::Time;
use mindustry::gen_::*;

#[test]
fn entities() {
    Time::get().delta = 1.0;
    mindustry::vars::Vars::set_collisions(mindustry::entities::entity_collisions::EntityCollisions::new());

    // Decal: Timed + Draw + Rot + Pos + Entity, pooled, groups all/draw
    let d = Decal::create();
    let id = d.id();
    d.set_lifetime(3.0);
    d.set_x(4.0);
    assert!(!d.is_added());
    d.add();
    assert!(d.is_added());
    assert_eq!(Groups::all().size(), 1);
    assert_eq!(Groups::draw().size(), 1);
    assert_eq!(d.java_to_string(), format!("Decal#{id}"));
    assert_eq!(d.class_id(), 8);
    assert!(d.as_timedc().is_some() && d.as_childc().is_none());

    Groups::update();
    Groups::update();
    assert!(d.is_added());
    Groups::update();
    // time reached lifetime: removed (and queued for freeing)
    assert!(!d.is_added());
    assert_eq!(Groups::all().size(), 0);
    assert_eq!(Groups::draw().size(), 0);
    assert_eq!(d.time(), 3.0);
    // freed at the next update: reset, new id
    Groups::update();
    assert_eq!(d.time(), 0.0);
    assert_eq!(d.x(), 0.0);
    assert!(d.id() > id);
    // reused by the pool
    let d2 = Decal::create();
    assert!(Rc::ptr_eq(&d, &d2));

    // mapping: class ids and names
    let e = EntityMapping::map(9).unwrap()();
    assert!(e.as_effect_statec().is_some());
    assert!(EntityMapping::map_name("Decal").is_some());
    assert!(EntityMapping::map_name("effect-state").is_some());

    // EffectState: child of a decal
    let parent = Decal::create();
    parent.set_x(10.0);
    parent.set_y(20.0);
    parent.set_rotation(90.0);
    let s = EffectState::create();
    s.set_x(11.0);
    s.set_y(20.0);
    s.set_rotation(0.0);
    s.set_lifetime(100.0);
    s.set_parent(Some(parent.rc_posc().unwrap()));
    s.set_rot_with_parent(true);
    s.add();
    assert_eq!(s.offset_x(), 1.0);
    assert_eq!(s.offset_pos(), -90.0);
    assert_eq!(s.offset_rot(), -90.0);
    parent.set_rotation(180.0);
    s.update();
    // rotated by 90 degrees around the parent
    assert!((s.x() - 10.0).abs() < 1e-5 && (s.y() - 21.0).abs() < 1e-5, "{} {}", s.x(), s.y());
    assert_eq!(s.rotation(), 90.0);
    assert_eq!(s.time(), 1.0);
    // effect group, not draw-only: EffectState is in groups effect and draw, not all
    assert_eq!(Groups::effect().size(), 1);
    assert_eq!(Groups::all().size(), 0);
}

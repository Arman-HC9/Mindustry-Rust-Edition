//! The AssetsProcess modules that only use arc-core (Sounds, Musics, Tex, Iconc) compile and work against its API.
#![allow(dead_code)]

mod sounds {
    include!("gen/sounds.rs");
}
mod musics {
    include!("gen/musics.rs");
}
mod tex {
    include!("gen/tex.rs");
}
mod iconc {
    include!("gen/iconc.rs");
}

#[test]
fn sound_ids() {
    use sounds::Sounds;
    let s = Sounds::shootMissile();
    let id = Sounds::get_sound_id(&s);
    assert_eq!(Sounds::NAMES[id as usize], "shootMissile");
    assert!(std::sync::Arc::ptr_eq(&Sounds::by_name("shootMissile").unwrap(), &s));
    //unknown sound: -1, getSound of an unregistered id: none
    assert_eq!(Sounds::get_sound_id(&Sounds::none()), -1);
    assert!(std::sync::Arc::ptr_eq(&Sounds::get_sound(id), &Sounds::none()));
    let custom = std::sync::Arc::new(arc_core::audio::sound::Sound::new());
    Sounds::register_sound(custom.clone(), 500);
    assert_eq!(Sounds::get_sound_id(&custom), 500);
    assert!(std::sync::Arc::ptr_eq(&Sounds::get_sound(500), &custom));
    Sounds::unregister_sound(&custom);
    assert_eq!(Sounds::get_sound_id(&custom), -1);
    assert_eq!(musics::Musics::NAMES.len(), 16);
}

#[test]
fn iconc() {
    use iconc::Iconc;
    assert_eq!(Iconc::codes().get(&"fileTextFill".to_string()), 61788);
    assert_eq!(Iconc::fileTextFill, 61788);
    assert_eq!(Iconc::code_to_name().get(61788).map(|s| s.as_str()), Some("fileTextFill"));
    assert_eq!(Iconc::all.len(), 138);
}

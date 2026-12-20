// port of: Mindustry-160.8/core/src/mindustry/editor/data/MapAudioView.java

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::audio::audio_source::AudioSource;
use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::slider::Slider;
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;

use crate::core::ui::UI;
use crate::editor::data::asset_view::AssetView;
use crate::editor::data::map_assets_dialog::MapAssetsDialog;
use crate::gen_::Icon;
use crate::mod_::data::data_asset::DataAsset;
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data::music_asset::MusicAsset;
use crate::mod_::data::sound_asset::SoundAsset;
use crate::mod_::data_audio_loader::PREFIX;
use crate::mod_::data_manager::DataManager;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `AudioSource` of a music or a sound asset.
#[derive(Clone)]
enum Src {
    Music(Arc<Music>),
    Sound(Arc<Sound>),
}

impl Src {
    fn dynamic(&self) -> &dyn AudioSource {
        match self {
            Src::Music(m) => &**m,
            Src::Sound(s) => &**s,
        }
    }

    fn count_playing(&self) -> i32 {
        Core::audio().count_playing(self.dynamic())
    }

    fn stop(&self) {
        Core::audio().stop(self.dynamic());
    }

    fn is_lazy(&self) -> bool {
        match self {
            Src::Music(_) => false,
            Src::Sound(s) => s.is_lazy(),
        }
    }

    fn same(&self, other: &Src) -> bool {
        match (self, other) {
            (Src::Music(a), Src::Music(b)) => Arc::ptr_eq(a, b),
            (Src::Sound(a), Src::Sound(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// `MapAudioView`
pub struct MapAudioView {
    pub type_: DataAssetType,
    last_playing: Rc<RefCell<Option<Src>>>,
}

impl MapAudioView {
    /// `new MapAudioView(DataAssetType type)`
    pub fn new(type_: DataAssetType) -> MapAudioView {
        MapAudioView { type_, last_playing: Rc::new(RefCell::new(None)) }
    }

    fn lookup(&self, name: &str) -> Option<Src> {
        let key = format!("{}{name}", PREFIX);
        if self.type_ == DataAssetType::music {
            Core::assets().get_or_null(&key, AssetType::of::<Arc<Music>>()).and_then(|a| a.downcast_ref::<Arc<Music>>().cloned()).map(Src::Music)
        } else {
            Core::assets().get_or_null(&key, AssetType::of::<Arc<Sound>>()).and_then(|a| a.downcast_ref::<Arc<Sound>>().cloned()).map(Src::Sound)
        }
    }
}

/// The invisible element that stops the playing source when removed and keeps the music silent while it plays.
struct Watcher {
    element: arc_core::scene::element::BaseElement,
    last_playing: Rc<RefCell<Option<Src>>>,
}

arc_core::impl_element!(Watcher, element, Watcher::VT);

impl Watcher {
    const VT: ElementVt = ElementVt { class_name: "mindustry.editor.data.MapAudioView$1", remove: Self::remove, act: Self::act, ..BaseElement::VT };

    fn remove(this: &dyn Element) -> bool {
        let w = this.find_class::<Watcher>().expect("Watcher");
        if let Some(l) = w.last_playing.borrow().as_ref() {
            l.stop();
        }
        BaseElement::remove(this)
    }

    fn act(this: &dyn Element, _delta: f32) {
        let w = this.find_class::<Watcher>().expect("Watcher");
        if w.last_playing.borrow().as_ref().is_some_and(|l| l.count_playing() > 0) {
            Vars::control().sound.keep_silent();
        }
    }
}

impl AssetView for MapAudioView {
    fn build(&self, diag: &Rc<MapAssetsDialog>, list: &Rc<Table>) {
        let type_ = self.type_;
        let assets = Vars::state().data.get_assets(type_);

        let h = 50.0;

        list.defaults().pad(4.0);
        for asset in &assets {
            let (name, path, cache) = {
                let b = asset.borrow();
                (b.base().name.clone(), b.base().path.clone(), b.base().get_cache_file())
            };
            if diag.search().is_some_and(|s| !name.to_lowercase().contains(&s)) {
                continue;
            }

            let file: Option<Fi> = cache;
            let audio_source = self.lookup(&name);

            match &audio_source {
                Some(src) if file.is_some() && (src.dynamic().valid() || src.is_lazy()) => {
                    let (src2, lp) = (src.clone(), self.last_playing.clone());
                    let src3 = src.clone();
                    list.button_icon_style_size(
                        Some(Icon::play()),
                        Styles::gray_squarei(),
                        Vars::iconMed,
                        Rc::new(move || {
                            if !src2.dynamic().valid() && !src2.is_lazy() {
                                Vars::ui().show_info("@asset.audio.invalid");
                                return;
                            }

                            let last = lp.borrow().clone();
                            if let Some(l) = last {
                                if l.count_playing() > 0 {
                                    l.stop();
                                    if l.same(&src2) {
                                        return;
                                    }
                                }
                            }

                            match &src2 {
                                Src::Music(m) => {
                                    *lp.borrow_mut() = Some(src2.clone());
                                    m.play();
                                }
                                Src::Sound(s) => {
                                    *lp.borrow_mut() = Some(src2.clone());
                                    s.play_on(&Vars::control().sound.ui_bus);
                                }
                            }
                        }),
                    )
                    .update(move |b| {
                        let style = b.get_style();
                        let mut st = arc_core::scene::ui::image_button::ImageButtonStyle::copy(&style);
                        st.image_up = Some(if !src3.is_lazy() && !src3.dynamic().valid() {
                            Icon::warning()
                        } else if src3.count_playing() > 0 {
                            Icon::pause()
                        } else {
                            Icon::play()
                        });
                        b.set_style(Rc::new(st));
                    })
                    .size(h);
                }
                _ => {
                    let broken = file.is_none();
                    list.button_icon_style_size(
                        Some(Icon::warning()),
                        Styles::gray_squarei(),
                        Vars::iconMed,
                        Rc::new(move || Vars::ui().show_info(if broken { "@asset.broken" } else { "@asset.audio.invalid" })),
                    )
                    .size(h);
                }
            }

            let w = if Vars::mobile() { 390.0 } else { 450.0 };
            let (src2, lp, name2) = (audio_source.clone(), self.last_playing.clone(), name.clone());
            list.table_background_cons(Some(Styles::gray_panel()), move |inn| {
                inn.left();
                let (src3, name3, name4) = (src2.clone(), name2.clone(), name2.clone());
                inn.table_cons(move |v| {
                    v.left();
                    let width = if matches!(src3, Some(Src::Music(_))) { w / 2.0 } else { w * 0.8 };
                    v.add_str(&format!("[accent]{name3}")).label_align(Align::left).left().ellipsis(true).width(width);
                    v.row();
                    if let Some(src) = &src3 {
                        let len = src.dynamic().get_length();
                        if src.dynamic().valid() {
                            v.add_str(&format!("[lightgray][[{}]", UI::format_time(len * 60.0))).left();
                        } else if let Src::Sound(s) = src {
                            // force-load sounds when viewing so that length/invalid status is shown
                            let vv = v.clone();
                            let s2 = s.clone();
                            let post = arc_core::rt::main_post::remote(move |_: ()| {
                                vv.add_str(&format!("[lightgray][[{}]", UI::format_time(s2.get_length() * 60.0))).left();
                            });
                            s.check_lazy_load(move || post.send(()));
                        }
                    }
                })
                .width(w / 2.0)
                .tooltip(&format!("dp-{}", name4.replace(' ', "_")));

                if let Some(Src::Music(m)) = &src2 {
                    let slider = Slider::new(0.0, m.get_length(), 0.1, false);
                    let (m2, lp2) = (m.clone(), lp.clone());
                    slider.moved(Rc::new(move |value: f32| {
                        if lp2.borrow().as_ref().is_some_and(|l| matches!(l, Src::Music(x) if Arc::ptr_eq(x, &m2))) {
                            m2.set_position(value);
                        }
                    }));
                    let (m2, lp2, sw) = (m.clone(), lp.clone(), Rc::downgrade(&slider));
                    slider.visible_by(Rc::new(move || {
                        let valid = lp2.borrow().as_ref().is_some_and(|l| matches!(l, Src::Music(x) if Arc::ptr_eq(x, &m2))) && m2.is_playing();
                        if valid {
                            if let Some(s) = sw.upgrade() {
                                s.set_value_fire(m2.get_position(), false);
                            }
                        }
                        valid
                    }));

                    let sw = Rc::downgrade(&slider);
                    let label = Label::new_prov(Rc::new(move || match sw.upgrade() {
                        Some(s) if s.visible() => UI::format_time(s.get_value() * 60.0),
                        _ => String::new(),
                    }));
                    label.set_alignment(Align::center);
                    label.set_style(Styles::outline_label());
                    label.set_touchable(Touchable::disabled);

                    inn.stack(vec![slider, label]).grow_x().height(42.0);
                }
            })
            .size_wh(w, h)
            .margin(10.0);

            let (f2, n2, p2) = (file.clone(), name.clone(), path.clone());
            list.button_icon_style_size(
                Some(Icon::export()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let f3 = f2.clone();
                    FileChooser::export(
                        &n2,
                        &Strings::get_file_extension(&p2),
                        Rc::new(move |out: &Fi| match &f3 {
                            Some(f) => {
                                f.copy_to(out);
                                Ok(())
                            }
                            None => Ok(()),
                        }),
                    );
                }),
            )
            .size(h)
            .disabled(file.is_none());

            let (diag2, asset2) = (diag.clone(), asset.clone());
            list.button_icon_style_size(
                Some(Icon::trash()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, asset3) = (diag2.clone(), asset2.clone());
                    Vars::ui().show_confirm_text(
                        "@asset.delete.confirm",
                        Rc::new(move || {
                            Vars::state().data.remove_asset(type_, &asset3);
                            Vars::state().data.reload_audio();
                            MapAssetsDialog::rebuild(&diag3);
                        }),
                    );
                }),
            )
            .size(h);

            list.row();
        }

        if list.get_children().is_empty() {
            list.add_str("@none.found");
        }

        let watcher = new_element(Watcher { element: arc_core::scene::element::BaseElement::new(), last_playing: self.last_playing.clone() });
        list.add(watcher);
    }

    fn build_buttons(&self, diag: &Rc<MapAssetsDialog>, buttons: &Rc<Table>) {
        let (diag, type_, lp) = (diag.clone(), self.type_, self.last_playing.clone());
        buttons
            .button_image(
                "@add",
                Icon::add(),
                Rc::new(move || {
                    let (diag, lp) = (diag.clone(), lp.clone());
                    FileChooser::open(&["ogg", "mp3"]).submit_multi(Rc::new(move |result: Vec<Fi>| {
                        for file in result {
                            let r = arc_core::rt::throwable::try_catch(|| {
                                let name = file.name_without_extension();
                                let path = file.name();
                                let other = Vars::state().data.get_assets(type_).iter().map(|p| {
                                    let b = p.borrow();
                                    (b.base().path.clone(), b.base().name.clone())
                                }).find(|(pp, pn)| pp.eq_ignore_ascii_case(&path) || pn.eq_ignore_ascii_case(&name));
                                if let Some((op, on)) = other {
                                    Vars::ui().show_error_message(&Core::bundle().format("asset.exists", &[FmtArg::Str(format!("{on} ({op})"))]));
                                    return false;
                                } else if Core::assets().get_or_null(&format!("dp-{name}"), AssetType::of::<Arc<Music>>()).is_some()
                                    || Core::assets().get_or_null(&format!("dp-{name}"), AssetType::of::<Arc<Sound>>()).is_some()
                                {
                                    Vars::ui().show_error_message(&Core::bundle().format("asset.exists.audio", &[FmtArg::Str(name)]));
                                    return false;
                                }

                                let asset = if type_ == DataAssetType::music { DataManager::wrap(MusicAsset::new()) } else { DataManager::wrap(SoundAsset::new()) };
                                {
                                    let mut b = asset.borrow_mut();
                                    b.base_mut().set_path(&path);
                                    b.update_data(&file.read_bytes());
                                }

                                Vars::state().data.add_asset(type_, asset);
                                true
                            });
                            match r {
                                Ok(true) => {}
                                Ok(false) => return,
                                Err(e) => Vars::ui().show_exception("", e.get_message().unwrap_or("null"), ""),
                            }
                        }

                        Vars::state().data.sort_assets(type_);
                        Vars::state().data.reload_audio();
                        MapAssetsDialog::rebuild(&diag);
                        *lp.borrow_mut() = None;
                    }));
                }),
            )
            .size_wh(190.0, 64.0);
    }
}

#[allow(dead_code)]
fn _unused(_: &DataAsset) {}

//! Oracle for arc.scene.style (drawable sizes, the atlas drawables, drawing): golden oracle/golden/StyleOracle.txt.
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::application::{AppPoster, Application, ApplicationType};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::texture_atlas::{TextureAtlas, TextureAtlasData};
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;
use arc_core::scene::style::base_drawable::BaseDrawable;
use arc_core::scene::style::drawable::Drawable;
use arc_core::scene::style::nine_patch_drawable::NinePatchDrawable;
use arc_core::scene::style::scaled_nine_patch_drawable::ScaledNinePatchDrawable;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::style::tiled_drawable::TiledDrawable;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::struct_::seq::Seq;

const GOLDEN: &str = include_str!("../../../oracle/golden/StyleOracle.txt");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn emit(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
}

#[derive(Default)]
struct DesktopApp {
    listeners: Seq<ListenerRef>,
}

impl Application for DesktopApp {
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef> {
        &mut self.listeners
    }

    fn get_type(&self) -> ApplicationType {
        ApplicationType::desktop
    }

    fn get_clipboard_text(&mut self) -> Option<String> {
        None
    }

    fn set_clipboard_text(&mut self, _text: &str) {}

    fn post(&mut self, runnable: Box<dyn FnOnce() + Send>) {
        runnable();
    }

    fn poster(&self) -> AppPoster {
        std::sync::Arc::new(|runnable| runnable())
    }

    fn exit(&mut self) {}
}

#[derive(Default)]
struct RecBatch {
    base: BatchBase,
}

impl Batch for RecBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, _texture: &Rc<Texture>, v: &[f32], offset: i32, count: i32) {
        let mut b = format!("V {count}:");
        for x in &v[offset as usize..(offset + count) as usize] {
            b.push(' ');
            b.push_str(&f(*x));
        }
        emit(b);
    }

    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        emit(format!(
            "R {} {} {} {} | {} {} {} {} {} {} {} c={}",
            f(region.u),
            f(region.v),
            f(region.u2),
            f(region.v2),
            f(x),
            f(y),
            f(origin_x),
            f(origin_y),
            f(width),
            f(height),
            f(rotation),
            f(self.base.color_packed.get())
        ));
    }

    fn flush(&self) {}
}

fn sizes(label: &str, d: &dyn Drawable) {
    emit(format!(
        "{label} {} min={}x{} lrtb={},{},{},{} img={}",
        d.to_java_string(),
        f(d.get_min_width()),
        f(d.get_min_height()),
        f(d.get_left_width()),
        f(d.get_right_width()),
        f(d.get_top_height()),
        f(d.get_bottom_height()),
        f(d.image_size())
    ));
}

fn atlas_bytes() -> Vec<u8> {
    fn s(v: &mut Vec<u8>, x: i16) {
        v.extend_from_slice(&x.to_be_bytes());
    }
    fn st(v: &mut Vec<u8>, x: &str) {
        s(v, x.len() as i16);
        v.extend_from_slice(x.as_bytes());
    }
    let mut v = b"AATLS".to_vec();
    v.push(0);
    v.push(1);
    st(&mut v, "page.png");
    s(&mut v, 64);
    s(&mut v, 64);
    v.extend_from_slice(&[0, 0, 0, 0]);
    v.extend_from_slice(&3i32.to_be_bytes());
    for (name, x, y, w, h, split) in [("button", 0, 0, 16, 16, true), ("plain", 16, 0, 8, 6, false), ("error", 32, 0, 4, 4, false)] {
        st(&mut v, name);
        for n in [x, y, w, h] {
            s(&mut v, n);
        }
        v.push(0);
        v.push(split as u8);
        if split {
            for n in [4, 5, 3, 6] {
                s(&mut v, n);
            }
        }
        v.push(split as u8);
        if split {
            for n in [1, 2, 3, 4] {
                s(&mut v, n);
            }
        }
    }
    v
}

#[test]
fn oracle_style() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    Core::set_batch(Rc::new(RecBatch::default()));
    Scl::set_product(1.5);

    let path = std::env::temp_dir().join(format!("style-oracle-{}.aatls", std::process::id()));
    std::fs::write(&path, atlas_bytes()).unwrap();
    let mut data = TextureAtlasData::new(&Fi::new(path.to_str().unwrap()), &Fi::new("."), false);
    for page in data.pages.items.iter_mut() {
        page.texture = Some(Rc::new(Texture::new_pixmap(&Pixmap::new(64, 64))));
    }
    let _ = std::fs::remove_file(&path);
    let atlas = TextureAtlas::new_data(Some(data));
    atlas.set_drawable_scale(2.0);

    emit(format!("scl {}", f(Scl::scl(3.0))));
    let plain = atlas.drawable("plain");
    sizes("plain", &*plain);
    emit(format!("cached {}", Rc::ptr_eq(&plain, &atlas.drawable("plain"))));
    let button = atlas.drawable("button");
    sizes("button", &*button);
    sizes("missing", &*atlas.drawable("missing"));
    emit(format!("drawables {}", atlas.get_drawables().size()));

    sizes("scaledCopy", &ScaledNinePatchDrawable::copy(&*button));
    sizes("npCopy", &NinePatchDrawable::copy(&*button));
    sizes("npTint", &*button.as_nine_patch_drawable().unwrap().tint(&Color::red));
    let plain_tr = plain.as_texture_region_drawable().unwrap();
    sizes("trCopy", &TextureRegionDrawable::copy(plain_tr));
    sizes("trTint", &*plain_tr.tint(&Color::blue));
    let tiled = TiledDrawable::copy(&*plain);
    sizes("tiled", &tiled);
    sizes("tiledTint", &*tiled.tint(&Color::green));
    let named = BaseDrawable::copy(&*plain);
    named.set_name(Some("named"));
    sizes("named", &BaseDrawable::copy(&named));
    sizes("scaledNew", &ScaledNinePatchDrawable::new_multiplier(atlas.create_patch("button").unwrap(), 0.5));

    emit("# draw".into());
    plain.draw(1.0, 2.0, 30.0, 40.0);
    plain.draw_transformed(1.0, 2.0, 3.0, 4.0, 30.0, 40.0, 2.0, 0.5, 45.0);
    atlas.drawable("plain").as_texture_region_drawable().unwrap().tint(&Color::red).draw(0.0, 0.0, 5.0, 5.0);
    tiled.draw(0.0, 0.0, 20.0, 13.0);
    tiled.set_tile_size(7.0, 4.0);
    tiled.draw(10.0, 10.0, 20.0, 9.0);
    button.draw(0.0, 0.0, 50.0, 30.0);
    button.draw_transformed(0.0, 0.0, 1.0, 1.0, 50.0, 30.0, 1.0, 1.0, 10.0);
    NinePatchDrawable::copy(&*button).draw(5.0, 5.0, 40.0, 20.0);

    emit("# patch".into());
    let p = atlas.create_patch("button").unwrap();
    emit(format!(
        "{} {} {} {} {} {}",
        f(p.get_total_width()),
        f(p.get_total_height()),
        f(p.get_pad_left()),
        f(p.get_pad_right()),
        f(p.get_pad_top()),
        f(p.get_pad_bottom())
    ));
    emit(if atlas.create_patch("nothing").is_none() { "null".into() } else { "?".into() });
    let r = arc_core::rt::throwable::try_catch(|| {
        atlas.create_patch("plain");
    });
    emit(format!("ERR {}", r.unwrap_err().message.unwrap_or_default()));

    let out = OUT.with(|o| o.borrow().clone());
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}

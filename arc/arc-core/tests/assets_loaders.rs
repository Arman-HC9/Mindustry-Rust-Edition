//! The default asset loaders through AssetManager: Texture, Pixmap, TextureAtlas (with its page texture as dependency), Font
//! (.fnt with page textures), Shader (.vert/.frag pair), I18NBundle; unloading disposes the assets.
use std::rc::Rc;

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::texture_loader::TextureParameter;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::font::Font;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl20::GL20;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmap_io::PixmapIO;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::nio_typed::IntBuffer;
use arc_core::util::i18_n_bundle::I18NBundle;

struct CompilingGL(i32);

impl GL20 for CompilingGL {
    fn gl_create_shader(&mut self, _type: i32) -> i32 {
        1
    }
    fn gl_create_program(&mut self) -> i32 {
        1
    }
    fn gl_gen_texture(&mut self) -> i32 {
        self.0 += 1;
        self.0
    }
    fn gl_get_shaderiv(&mut self, _shader: i32, _pname: i32, params: &IntBuffer) {
        params.duplicate().put_at(0, 1);
    }
    fn gl_get_programiv(&mut self, _program: i32, _pname: i32, params: &IntBuffer) {
        params.duplicate().put_at(0, 1);
    }
}

/// The binary `.aatls` format (TexturePacker): header, version, then per page an EOF-check byte and its regions.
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
    v.push(1); // EOF check byte
    st(&mut v, "page.png");
    s(&mut v, 16);
    s(&mut v, 16);
    v.extend_from_slice(&[0, 1, 0, 0]); // nearest, linear, clamp, clamp (ordinals)
    v.extend_from_slice(&2i32.to_be_bytes());
    for (name, x) in [("white", 0i16), ("circle", 4)] {
        st(&mut v, name);
        s(&mut v, x);
        s(&mut v, 0);
        s(&mut v, 4);
        s(&mut v, 4);
        v.extend_from_slice(&[0, 0, 0]); // no offsets, splits, pads
    }
    v
}

#[test]
fn default_loaders() {
    Core::set_gl(Box::new(CompilingGL(0)));
    Core::set_graphics(Box::new(MockGraphics::new()));

    let dir = std::env::temp_dir().join(format!("assets-loaders-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("oracle/data/sub")).unwrap();
    let root = dir.to_str().unwrap().to_string();
    let file = |name: &str| Fi::new(&format!("{root}/{name}"));
    let mut pix = Pixmap::new(16, 16);
    pix.fill(0x336699ff);
    for name in ["page.png", "oracle/data/test.png", "oracle/data/sub/test2.png", "tex.png", "pix.png"] {
        PixmapIO::write_png(&file(name), &pix);
    }
    std::fs::write(dir.join("sprites.aatls"), atlas_bytes()).unwrap();
    std::fs::write(dir.join("oracle/data/test.fnt"), include_str!("../../../oracle/data/test.fnt")).unwrap();
    std::fs::write(dir.join("blur.vert"), "attribute vec4 a_position;\nvoid main(){ gl_Position = a_position; }\n").unwrap();
    std::fs::write(dir.join("blur.frag"), "void main(){ gl_FragColor = vec4(1.0); }\n").unwrap();
    std::fs::write(dir.join("bundle.properties"), "hello = Hello {0}!\n").unwrap();

    // relative paths, like the internal resolver of the game
    std::env::set_current_dir(&dir).unwrap();
    let mut assets = AssetManager::with_resolver(Rc::new(|name: &str| Fi::with_type(name, arc_core::files_class::FileType::internal)));
    let params = TextureParameter { min_filter: TextureFilter::linear, ..TextureParameter::default() };
    assets.load_params("tex.png", AssetType::of::<Texture>(), Some(Rc::new(params)));
    assets.load("pix.png", AssetType::of::<Pixmap>());
    assets.load("sprites.aatls", AssetType::of::<TextureAtlas>());
    assets.load("oracle/data/test.fnt", AssetType::of::<Font>());
    assets.load("blur.frag", AssetType::of::<Shader>());
    assets.load("bundle", AssetType::of::<I18NBundle>());
    assets.finish_loading();

    let tex = assets.get_typed::<Texture>("tex.png");
    assert_eq!((tex.width(), tex.height(), tex.get_min_filter()), (16, 16, TextureFilter::linear));
    let pixmap = assets.get_typed::<Pixmap>("pix.png");
    assert_eq!(pixmap.get_raw(3, 3), 0x336699ff);

    let atlas = assets.get_typed::<TextureAtlas>("sprites.aatls");
    let page = assets.get_typed::<Texture>("page.png");
    let circle = atlas.find("circle");
    assert!(Rc::ptr_eq(circle.texture.as_ref().unwrap(), &page));
    assert_eq!((circle.get_x(), circle.width, circle.u), (4, 4, 0.25));
    assert_eq!(page.get_mag_filter(), TextureFilter::linear);

    let font = assets.get_typed::<Font>("oracle/data/test.fnt");
    assert_eq!(font.get_regions().borrow().size(), 2);
    assert_eq!(font.get_line_height(), 18.0);
    let _shader = assets.get_typed::<Shader>("blur.frag");
    let bundle = assets.get_typed::<I18NBundle>("bundle");
    assert_eq!(bundle.format("hello", &[arc_core::rt::message_format::FmtArg::Str("world".into())]), "Hello world!");

    assert!(!tex.is_disposed());
    assets.unload("tex.png");
    assert!(tex.is_disposed());
    let _ = std::fs::remove_dir_all(&dir);
}

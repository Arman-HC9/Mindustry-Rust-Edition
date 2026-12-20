//! Oracle for the tiled extension (golden: oracle/golden/TiledOracle.txt): XmlReader and TmxMapLoader.loadTilemap on
//! oracle/tiled_map.tmx, textures on the mock GL.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::rt::java::float_to_string as f;
use arc_ext_tiled::maps::image_layer::ImageLayer;
use arc_ext_tiled::maps::loaders::image_resolver::ImageResolver;
use arc_ext_tiled::maps::loaders::tmx_map_loader::TmxMapLoader;
use arc_ext_tiled::maps::loaders::xml_reader::XmlReader;
use arc_ext_tiled::maps::map_group_layer::MapGroupLayer;
use arc_ext_tiled::maps::map_layer::{MapLayerExt, MapLayerT};
use arc_ext_tiled::maps::map_object::MapObjectT;
use arc_ext_tiled::maps::map_properties::{MapProperties, MapValue};
use arc_ext_tiled::maps::objects::ellipse_map_object::EllipseMapObject;
use arc_ext_tiled::maps::objects::polygon_map_object::PolygonMapObject;
use arc_ext_tiled::maps::objects::polyline_map_object::PolylineMapObject;
use arc_ext_tiled::maps::objects::rectangle_map_object::RectangleMapObject;
use arc_ext_tiled::maps::objects::tile_map_object::TileMapObject;
use arc_ext_tiled::maps::tile_layer::TileLayer;

const GOLDEN: &str = include_str!("../../../oracle/golden/TiledOracle.txt");
const TMX: &str = include_str!("../../../oracle/tiled_map.tmx");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn p(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
}

fn value(v: &MapValue) -> String {
    match v {
        MapValue::Null => "null".into(),
        MapValue::Str(s) => s.clone(),
        MapValue::Int(i) => i.to_string(),
        MapValue::Float(x) => f(*x),
        MapValue::Bool(b) => b.to_string(),
        MapValue::Color(c) => c.to_string(),
    }
}

fn props(props: &MapProperties) -> String {
    let mut b = String::from("{");
    for k in props.get_keys() {
        b.push_str(&format!("{k}={};", value(props.get(k).unwrap())));
    }
    b.push('}');
    b
}

fn floats(v: &[f32]) -> String {
    format!("[{}]", v.iter().map(|x| f(*x)).collect::<Vec<_>>().join(", "))
}

fn name(n: &Option<String>) -> String {
    n.clone().unwrap_or_else(|| "null".into())
}

fn object(o: &dyn MapObjectT, indent: &str) {
    let a = o.as_any();
    let (class, shape) = if let Some(r) = a.downcast_ref::<RectangleMapObject>() {
        ("RectangleMapObject", r.rect.to_string())
    } else if let Some(e) = a.downcast_ref::<EllipseMapObject>() {
        let e = &e.ellipse;
        ("EllipseMapObject", format!("{},{},{},{}", f(e.x), f(e.y), f(e.width), f(e.height)))
    } else if let Some(q) = a.downcast_ref::<PolygonMapObject>() {
        let q = &q.polygon;
        ("PolygonMapObject", format!("{},{}{}", f(q.get_x()), f(q.get_y()), floats(q.get_vertices())))
    } else if let Some(q) = a.downcast_ref::<PolylineMapObject>() {
        let q = &q.polyline;
        ("PolylineMapObject", format!("{},{}{}", f(q.get_x()), f(q.get_y()), floats(q.get_vertices())))
    } else if let Some(t) = a.downcast_ref::<TileMapObject>() {
        let tx = &t.texture;
        let r = tx.texture_region.as_ref().unwrap();
        (
            "TileMapObject",
            format!(
                "{},{},{},{},{},{},{},{},{},{}",
                t.tile.borrow().id,
                t.flip_horizontally,
                t.flip_vertically,
                f(tx.x),
                f(tx.y),
                f(tx.scale_x),
                f(tx.scale_y),
                f(tx.rotation),
                f(r.u),
                f(r.u2)
            ),
        )
    } else {
        ("MapObject", String::new())
    };
    let b = o.base();
    p(format!("{indent}object {class} {} {} {shape} {}", name(&b.name), b.visible, props(&b.properties)));
}

fn layer(l: &dyn MapLayerT, indent: &str) {
    let b = l.base();
    let a = l.as_any();
    let class = if a.is::<TileLayer>() {
        "TileLayer"
    } else if a.is::<MapGroupLayer>() {
        "MapGroupLayer"
    } else if a.is::<ImageLayer>() {
        "ImageLayer"
    } else {
        "MapLayer"
    };
    p(format!(
        "{indent}layer {} {class} {} {} {} {} {} {} {}",
        name(&b.name.borrow()),
        f(b.opacity.get()),
        b.visible.get(),
        f(l.get_offset_x()),
        f(l.get_offset_y()),
        f(l.get_render_offset_x()),
        f(l.get_render_offset_y()),
        props(&b.properties.borrow())
    ));
    if let Some(t) = a.downcast_ref::<TileLayer>() {
        let mut s = String::new();
        for y in 0..t.height {
            for x in 0..t.width {
                match t.get_cell(x, y) {
                    None => s.push('-'),
                    Some(c) => s.push_str(&format!("{}:{}:{}:{}", c.tile.unwrap().borrow().id, c.flip_horizontally, c.flip_vertically, c.rotation)),
                }
                s.push(' ');
            }
        }
        p(format!("{indent} cells {} {} {s}", f(t.tile_width), f(t.tile_height)));
    } else if let Some(g) = a.downcast_ref::<MapGroupLayer>() {
        for c in g.layers.borrow().iter() {
            layer(&**c, &format!("{indent}  "));
        }
    } else if let Some(i) = a.downcast_ref::<ImageLayer>() {
        let r = i.region.borrow();
        let r = r.as_ref().unwrap();
        p(format!("{indent} image {} {} {} {}", f(i.x.get()), f(i.y.get()), r.width, r.height));
    }
    for o in b.objects.borrow().iter() {
        object(&*o.borrow(), &format!("{indent} "));
    }
}

struct Resolver {
    textures: RefCell<HashMap<String, Rc<Texture>>>,
}

impl ImageResolver for Resolver {
    fn get_image(&self, name: &str) -> TextureRegion {
        let (w, h) = if name.ends_with("sheet.png") {
            (54, 30)
        } else if name.ends_with("a.png") {
            (10, 12)
        } else if name.ends_with("b.png") {
            (7, 5)
        } else {
            (30, 20)
        };
        p(format!("resolve {name}"));
        let t = self.textures.borrow_mut().entry(name.to_string()).or_insert_with(|| Rc::new(Texture::new_pixmap(&Pixmap::new(w, h)))).clone();
        TextureRegion::new_texture(&t)
    }
}

#[test]
fn tiled_matches_java() {
    Core::set_gl(Box::new(MockGL20));

    let mut reader = XmlReader::new();
    let root = reader.parse("<a x=\"1\"><b>t &amp; u<![CDATA[<raw>]]></b><!-- c --><c y='2' z=\"3\"/>tail</a>").unwrap();
    p(format!("xml {}", root.borrow().to_string().replace('\n', "|").replace('\t', "_")));
    let r = root.borrow();
    p(format!(
        "xmlget {} {} {} {} {} {} {}",
        r.get("x"),
        r.get("b"),
        r.get_child_by_name("c").unwrap().borrow().get_int_attribute("z"),
        r.get_child_by_name_recursive("c").unwrap().borrow().get_attribute("y"),
        r.get_children_by_name_recursively("c").len(),
        r.has_child("d"),
        r.get_text().unwrap()
    ));
    drop(r);

    let mut loader = TmxMapLoader::with_resolver(Rc::new(|n: &str| Fi::new(n)));
    let resolver = Resolver { textures: RefCell::new(HashMap::new()) };
    let root = loader.base.xml.parse(TMX).unwrap();
    loader.base.root = Some(root.clone());
    let map = loader.load_tilemap(&root, &Fi::new("maps/level/tiled_map.tmx"), &resolver);
    p(format!("map {}", props(&map.properties)));
    for ts in map.tilesets.iter() {
        p(format!("tileset {} {} {}", name(&ts.name), ts.size(), props(&ts.properties)));
        for id in 0..40 {
            let Some(t) = ts.get(id) else { continue };
            let mut t = t.borrow_mut();
            let pr = props(t.get_properties());
            p(format!(" tile {} {} {} {} {} {} {} {pr}", t.id, f(t.offset_x), f(t.offset_y), t.region.get_x(), t.region.get_y(), t.region.width, t.region.height));
            for o in t.get_objects().iter() {
                object(&*o.borrow(), "  ");
            }
        }
    }
    for l in &map.layers {
        layer(&**l, "");
    }
    p(format!("getLayer {} {}", name(&map.get_layer("objects").unwrap().base().name.borrow()), if map.get_layer("nope").is_none() { "null" } else { "?" }));

    let out = OUT.with(|o| o.borrow().clone());
    let golden: Vec<&str> = GOLDEN.split('\n').collect();
    let out_lines: Vec<String> = out.join("\n").split('\n').map(str::to_string).collect();
    for (i, (a, b)) in out_lines.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out_lines.len() + 1, golden.len());
}

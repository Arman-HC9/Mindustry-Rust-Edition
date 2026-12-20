// port of: Arc-160.8/arc-core/src/arc/graphics/Colors.java

//! A general purpose class containing named colors that can be changed at will. For example,
//! the markup language defined by `BitmapFontCache` uses this class to retrieve colors and the
//! user can define his own colors.
//!
//! Port note: colors are stored by value; `get` returns a copy.

use super::color::Color;
use crate::rt::global::Global;
use crate::struct_::ordered_map::OrderedMap;

static MAP: Global<OrderedMap<String, Color>> = Global::lazy(|| {
    let mut map = OrderedMap::new();
    Colors::reset_into(&mut map);
    map
});

pub struct Colors;

impl Colors {
    /// The color map.
    pub fn get_colors() -> &'static mut OrderedMap<String, Color> {
        MAP.get()
    }

    /// Convenience method to lookup a color by name.
    pub fn get(name: &str) -> Option<Color> {
        MAP.get().get(&name.to_string()).copied()
    }

    /// Convenience method to add a color with its name. Returns the previous color, if any.
    pub fn put(name: &str, color: Color) -> Option<Color> {
        MAP.get().put(name.to_string(), color)
    }

    /// Resets the color map to the predefined colors.
    pub fn reset() {
        Self::reset_into(MAP.get());
    }

    fn reset_into(map: &mut OrderedMap<String, Color>) {
        map.clear();
        let mut put = |k: &str, c: Color| {
            map.put(k.to_string(), c);
        };
        put("CLEAR", Color::clear);
        put("BLACK", Color::black);

        put("WHITE", Color::white);
        put("LIGHT_GRAY", Color::lightGray);
        put("GRAY", Color::gray);
        put("DARK_GRAY", Color::darkGray);
        put("LIGHT_GREY", Color::lightGray);
        put("GREY", Color::gray);
        put("DARK_GREY", Color::darkGray);

        put("BLUE", Color::royal); //overridden for better visuals
        put("NAVY", Color::navy);
        put("ROYAL", Color::royal);
        put("SLATE", Color::slate);
        put("SKY", Color::sky);
        put("CYAN", Color::cyan);
        put("TEAL", Color::teal);

        put("GREEN", Color::value_of("38d667")); //overridden for better visuals
        put("ACID", Color::acid);
        put("LIME", Color::lime);
        put("FOREST", Color::forest);
        put("OLIVE", Color::olive);

        put("YELLOW", Color::yellow);
        put("GOLD", Color::gold);
        put("GOLDENROD", Color::goldenrod);
        put("ORANGE", Color::orange);

        put("BROWN", Color::brown);
        put("TAN", Color::tan);
        put("BRICK", Color::brick);

        put("RED", Color::value_of("e55454")); //overridden for better visuals
        put("SCARLET", Color::scarlet);
        put("CRIMSON", Color::crimson);
        put("CORAL", Color::coral);
        put("SALMON", Color::salmon);
        put("PINK", Color::pink);
        put("MAGENTA", Color::magenta);

        put("PURPLE", Color::purple);
        put("VIOLET", Color::violet);
        put("MAROON", Color::maroon);

        // map.copy() is a plain ObjectMap: its `each` follows table order.
        let copy = map.copy();
        copy.each(|key, val| {
            map.put(key.to_lowercase().replace('_', ""), *val);
        });
    }
}

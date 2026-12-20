// port of: Mindustry-160.8/core/src/mindustry/world/ColorMapper.java

use arc_core::graphics::color::Color;
use arc_core::rt::global::Global;
use arc_core::struct_::int_map::IntMap;

use crate::content::blocks::Blocks;
use crate::vars::Vars;
use crate::world::block::BlockT;

struct ColorMapperData {
    color2block: IntMap<&'static dyn BlockT>,
}

static DATA: Global<ColorMapperData> = Global::lazy(|| ColorMapperData { color2block: IntMap::new() });

/// `ColorMapper`
pub struct ColorMapper;

impl ColorMapper {
    /// `get(int color)`
    pub fn get(color: i32) -> &'static dyn BlockT {
        let air = Blocks::air();
        *DATA.get().color2block.get_or(color, &air)
    }

    /// `load()`
    pub fn load() {
        let d = DATA.get();
        d.color2block.clear();

        for block in Vars::content().blocks() {
            d.color2block.put(block.map_color.get().rgba(), block);
        }

        d.color2block.put(Color::rgba8888_f(0.0, 0.0, 0.0, 1.0), Blocks::air());
    }
}

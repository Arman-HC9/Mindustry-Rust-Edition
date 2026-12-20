// port of: Mindustry-160.8/core/src/mindustry/logic/LCategory.java

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::rt::global::Global;

use crate::graphics::pal::Pal;

static ALL: Global<Vec<&'static LCategory>> = Global::lazy(Vec::new);

/// `LCategory`: a category of logic instructions.
pub struct LCategory {
    pub name: String,
    pub id: i32,
    pub color: Color,
    /// name of the `Icon` drawable (`icon`); resolved on use because the constants are created before the fonts are loaded
    icon_name: Option<&'static str>,
}

arc_core::java_statics! {
    LCategory {
        unknown = LCategory::new("unknown", Pal::darkishGray),
        io = LCategory::new_icon("io", Pal::logicIo, "logicSmall"),
        block = LCategory::new_icon("block", Pal::logicBlocks, "effectSmall"),
        operation = LCategory::new_icon("operation", Pal::logicOperations, "settingsSmall"),
        control = LCategory::new_icon("control", Pal::logicControl, "rotateSmall"),
        unit = LCategory::new_icon("unit", Pal::logicUnits, "unitsSmall"),
        world = LCategory::new_icon("world", Pal::logicWorld, "terrainSmall"),
    }
}

impl LCategory {
    /// `all`
    pub fn all() -> &'static Vec<&'static LCategory> {
        // the class initializer creates the constants
        let _ = LCategory::unknown();
        ALL.get()
    }

    /// `LCategory(String name, Color color)`
    pub fn new(name: &str, color: Color) -> &'static LCategory {
        Self::make(name, color, None)
    }

    /// `LCategory(String name, Color color, Drawable icon)` (the icon is the `Icon` drawable of that name)
    pub fn new_icon(name: &str, color: Color, icon: &'static str) -> &'static LCategory {
        Self::make(name, color, Some(icon))
    }

    fn make(name: &str, color: Color, icon_name: Option<&'static str>) -> &'static LCategory {
        let c: &'static LCategory = Box::leak(Box::new(LCategory { name: name.to_string(), id: ALL.get().len() as i32, color, icon_name }));
        ALL.get().push(c);
        c
    }

    /// `icon`
    pub fn icon(&self) -> Option<arc_core::scene::style::drawable::DrawableRef> {
        self.icon_name.map(|n| crate::gen_::Icon::icons().get(&n.to_string()).cloned().unwrap_or_else(crate::gen_::Icon::cancel))
    }

    /// `localized()`
    pub fn localized(&self) -> String {
        Core::bundle().get(&format!("lcategory.{}", self.name))
    }

    /// `description()`
    pub fn description(&self) -> String {
        Core::bundle().get(&format!("lcategory.{}.description", self.name))
    }

    /// `compareTo(LCategory o)`
    pub fn compare_to(&self, o: &LCategory) -> i32 {
        self.id - o.id
    }
}

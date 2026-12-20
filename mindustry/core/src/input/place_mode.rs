// port of: Mindustry-160.8/core/src/mindustry/input/PlaceMode.java

/// `PlaceMode`
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[allow(non_camel_case_types)]
pub enum PlaceMode {
    #[default]
    none,
    breaking,
    placing,
    schematicSelect,
    rebuildSelect,
}

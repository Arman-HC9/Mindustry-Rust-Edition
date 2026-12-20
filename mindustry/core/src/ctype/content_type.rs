// port of: Mindustry-160.8/core/src/mindustry/ctype/ContentType.java

//! Do not rearrange, ever!
//!
//! Port notes: `contentClass` is the Java class name of the content type (`content_class()`); the folder name is
//! `folder_name()`.

arc_core::java_enum! {
    pub enum ContentType {
        item,
        block,
        mech_UNUSED,
        bullet,
        liquid,
        status,
        unit,
        weather,
        effect_UNUSED,
        sector,
        loadout_UNUSED,
        typeid_UNUSED,
        error,
        planet,
        ammo_UNUSED,
        team,
        unitCommand,
        unitStance,
    }
}

impl ContentType {
    /// `all`
    pub const all: &'static [ContentType] = <ContentType as arc_core::rt::java::JavaEnum>::ALL;

    /// `contentClass`: the Java class of this type's content, `null` for unused types.
    pub fn content_class(self) -> Option<&'static str> {
        Some(match self {
            ContentType::item => "mindustry.type.Item",
            ContentType::block => "mindustry.world.Block",
            ContentType::bullet => "mindustry.entities.bullet.BulletType",
            ContentType::liquid => "mindustry.type.Liquid",
            ContentType::status => "mindustry.type.StatusEffect",
            ContentType::unit => "mindustry.type.UnitType",
            ContentType::weather => "mindustry.type.Weather",
            ContentType::sector => "mindustry.type.SectorPreset",
            ContentType::planet => "mindustry.type.Planet",
            ContentType::team => "mindustry.type.TeamEntry",
            ContentType::unitCommand => "mindustry.ai.UnitCommand",
            ContentType::unitStance => "mindustry.ai.UnitStance",
            _ => return None,
        })
    }

    /// `folderName`
    pub fn folder_name(self) -> &'static str {
        match self {
            ContentType::item => "items",
            ContentType::block => "blocks",
            ContentType::bullet => "bullets",
            ContentType::liquid => "liquids",
            ContentType::status => "statuses",
            ContentType::unit => "units",
            ContentType::weather => "weather",
            ContentType::sector => "sectors",
            ContentType::planet => "planets",
            ContentType::team => "teams",
            ContentType::unitCommand => "unitCommands",
            ContentType::unitStance => "unitStances",
            _ => "unused",
        }
    }
}

//! The @Struct classes of Mindustry's core, as Rust (read by the generator, never compiled).
#![cfg(any())]

/// ai/ControlPathfinder.java
#[struct_]
struct FieldIndexStruct {
    pos: i32,
    #[struct_field(8)]
    cost_id: i32,
    #[struct_field(8)]
    team: i32,
}

#[struct_]
struct IntraEdgeStruct {
    #[struct_field(8)]
    dir: i32,
    #[struct_field(8)]
    portal: i32,
    cost: f32,
}

#[struct_]
struct NodeIndexStruct {
    #[struct_field(22)]
    cluster: i32,
    #[struct_field(2)]
    dir: i32,
    #[struct_field(8)]
    portal: i32,
}

/// ai/Pathfinder.java
#[struct_]
struct PathTileStruct {
    #[struct_field(8)]
    health: i32,
    #[struct_field(8)]
    team: i32,
    solid: bool,
    liquid: bool,
    leg_solid: bool,
    near_liquid: bool,
    near_ground: bool,
    near_solid: bool,
    near_leg_solid: bool,
    deep: bool,
    damages: bool,
    all_deep: bool,
    near_deep: bool,
    team_passable: bool,
}

/// editor/DrawOperation.java
#[struct_]
struct TileOpStruct {
    #[struct_field(14)]
    x: i32,
    #[struct_field(14)]
    y: i32,
    #[struct_field(3)]
    r#type: i32,
    value: i32,
}

#[struct_]
struct TileOpDataStruct {
    data: i8,
    floor_data: i8,
    overlay_data: i8,
}

/// game/AttackIndicators.java
#[struct_]
struct IndicatorStruct {
    pos: i32,
    time: f32,
}

/// game/FogControl.java
#[struct_]
struct FogEventStruct {
    #[struct_field(16)]
    x: i32,
    #[struct_field(16)]
    y: i32,
    #[struct_field(16)]
    radius: i32,
    #[struct_field(8)]
    team: i32,
}

/// maps/filters/GenerateFilter.java
#[struct_]
struct PackTileStruct {
    block: i16,
    floor: i16,
    overlay: i16,
}

/// world/DirectionalItemBuffer.java
#[struct_]
struct BufferItemStruct {
    item: i16,
    time: f32,
}

#[struct_]
struct BufferItemLegacyStruct {
    item: i8,
    time: f32,
}

/// world/ItemBuffer.java
#[struct_]
struct TimeItemStruct {
    data: i16,
    item: i16,
    time: f32,
}

/// world/Tile.java
#[struct_]
struct PackedTileDataStruct {
    extra_data: i32,
    data: i8,
    floor_data: i8,
    overlay_data: i8,
}

/// world/blocks/environment/CharacterOverlay.java
#[struct_]
struct CharOverlayDataStruct {
    #[struct_field(6)]
    character: i8,
    #[struct_field(2)]
    rotation: i8,
}

/// world/blocks/environment/TiledFloor.java
#[struct_]
struct TiledStateStruct {
    #[struct_field(4)]
    x: i32,
    #[struct_field(4)]
    y: i32,
    #[struct_field(8)]
    size: i32,
    changes: i32,
}

/// world/blocks/logic/LogicDisplay.java
#[struct_]
struct DisplayCmdStruct {
    #[struct_field(4)]
    pub r#type: i32,
    #[struct_field(10)]
    pub x: i32,
    #[struct_field(10)]
    pub y: i32,
    #[struct_field(10)]
    pub p1: i32,
    #[struct_field(10)]
    pub p2: i32,
    #[struct_field(10)]
    pub p3: i32,
    #[struct_field(10)]
    pub p4: i32,
}

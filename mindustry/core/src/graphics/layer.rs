// port of: Mindustry-160.8/core/src/mindustry/graphics/Layer.java

//! Stores constants for sorting layers. Values should be stored in increments of 10.

pub struct Layer;

#[allow(non_upper_case_globals)]
impl Layer {
    /// min layer
    pub const min: f32 = -11.0;
    /// background, which may be planets or an image or nothing at all
    pub const background: f32 = -10.0;
    /// floor tiles
    pub const floor: f32 = 0.0;
    /// scorch marks on the floor
    pub const scorch: f32 = 10.0;
    /// things such as spent casings or rubble
    pub const debris: f32 = 20.0;
    /// stuff under blocks, like connections of conveyors/conduits
    pub const blockUnder: f32 = 29.5;
    /// base block layer - most blocks go here
    pub const block: f32 = 30.0;
    /// layer for cracks over blocks, batched to prevent excessive texture swaps
    pub const blockCracks: f32 = 30.0 + 0.1;
    /// some blocks need to draw stuff after cracks
    pub const blockAfterCracks: f32 = 30.0 + 0.2;
    /// informal layer used for additive blending overlay, grouped together to reduce draw calls
    pub const blockAdditive: f32 = 31.0;
    /// props such as boulders
    pub const blockProp: f32 = 32.0;
    /// things drawn over blocks (intermediate layer)
    pub const blockOver: f32 = 35.0;
    /// blocks currently in progress *shaders used*
    pub const blockBuilding: f32 = 40.0;
    /// turrets
    pub const turret: f32 = 50.0;
    /// special layer for turret additive blending heat stuff
    pub const turretHeat: f32 = 50.1;
    /// ground units
    pub const groundUnit: f32 = 60.0;
    /// power lines
    pub const power: f32 = 70.0;
    /// certain multi-legged units
    pub const legUnit: f32 = 75.0;
    /// darkness over block clusters
    pub const darkness: f32 = 80.0;
    /// building plans
    pub const plans: f32 = 85.0;
    /// flying units (low altitude)
    pub const flyingUnitLow: f32 = 90.0;
    /// bullets *bloom begin*
    pub const bullet: f32 = 100.0;
    /// effects *bloom end*
    pub const effect: f32 = 110.0;
    /// flying units
    pub const flyingUnit: f32 = 115.0;
    /// overlaid UI, like block config guides
    pub const overlayUI: f32 = 120.0;
    /// build beam effects
    pub const buildBeam: f32 = 122.0;
    /// shield effects
    pub const shields: f32 = 125.0;
    /// weather effects, e.g. rain and snow
    pub const weather: f32 = 130.0;
    /// light rendering *shaders used*
    pub const light: f32 = 140.0;
    /// names of players in the game
    pub const playerName: f32 = 150.0;
    /// fog of war effect, if applicable
    pub const fogOfWar: f32 = 155.0;
    /// space effects, currently only the land and launch effects
    pub const space: f32 = 160.0;
    /// the end of all layers
    pub const end: f32 = 200.0;
    /// things after pixelation - used for text
    pub const endPixeled: f32 = 210.0;
    /// max layer
    pub const max: f32 = 220.0;

    /// `Layer.class.getFields()` as (name, value), in declaration order (the logic editor lists them)
    pub const FIELDS: [(&'static str, f32); 35] = [("min", Self::min), ("background", Self::background), ("floor", Self::floor), ("scorch", Self::scorch), ("debris", Self::debris), ("blockUnder", Self::blockUnder), ("block", Self::block), ("blockCracks", Self::blockCracks), ("blockAfterCracks", Self::blockAfterCracks), ("blockAdditive", Self::blockAdditive), ("blockProp", Self::blockProp), ("blockOver", Self::blockOver), ("blockBuilding", Self::blockBuilding), ("turret", Self::turret), ("turretHeat", Self::turretHeat), ("groundUnit", Self::groundUnit), ("power", Self::power), ("legUnit", Self::legUnit), ("darkness", Self::darkness), ("plans", Self::plans), ("flyingUnitLow", Self::flyingUnitLow), ("bullet", Self::bullet), ("effect", Self::effect), ("flyingUnit", Self::flyingUnit), ("overlayUI", Self::overlayUI), ("buildBeam", Self::buildBeam), ("shields", Self::shields), ("weather", Self::weather), ("light", Self::light), ("playerName", Self::playerName), ("fogOfWar", Self::fogOfWar), ("space", Self::space), ("end", Self::end), ("endPixeled", Self::endPixeled), ("max", Self::max)];
}

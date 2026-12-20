// port of: Mindustry-160.8/core/src/mindustry/graphics/Pal.java

//! The game's color palette.
//!
//! Port notes: the Java fields are mutable `Color` objects that the game never reassigns or mutates (copies are taken
//! with `cpy()`): they are constants here, like Arc's `Color::white`. Values are computed exactly as `Color.valueOf`
//! (`channel / 255f`) and `Color.mul` (clamped).

use arc_core::graphics::color::Color;

pub struct Pal;

/// `color.a(alpha)` on a fresh color.
const fn with_a(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

/// `color.cpy().mul(value)`: rgb multiplied, then every channel clamped to 0-1.
const fn mul_clamped(c: Color, v: f32) -> Color {
    const fn clamp(x: f32) -> f32 {
        if x < 0.0 {
            0.0
        } else if x > 1.0 {
            1.0
        } else {
            x
        }
    }
    Color { r: clamp(c.r * v), g: clamp(c.g * v), b: clamp(c.b * v), a: clamp(c.a) }
}

#[allow(non_upper_case_globals)]
impl Pal {
    pub const water: Color = Color::from_rgba8888(0x596ab8ffu32 as i32);
    pub const darkOutline: Color = Color::from_rgba8888(0x2d2f39ffu32 as i32);
    pub const thoriumPink: Color = Color::from_rgba8888(0xf9a3c7ffu32 as i32);
    pub const coalBlack: Color = Color::from_rgba8888(0x272727ffu32 as i32);
    pub const items: Color = Color::from_rgba8888(0x2ea756ffu32 as i32);
    pub const command: Color = Color::from_rgba8888(0xeab678ffu32 as i32);
    pub const sap: Color = Color::from_rgba8888(0x665c9fffu32 as i32);
    pub const sapBullet: Color = Color::from_rgba8888(0xbf92f9ffu32 as i32);
    pub const sapBulletBack: Color = Color::from_rgba8888(0x6d56bfffu32 as i32);
    pub const suppress: Color = mul_clamped(Pal::sap, 1.6);
    pub const regen: Color = Color::from_rgba8888(0xd1efffffu32 as i32);
    pub const reactorPurple: Color = Color::from_rgba8888(0xbf92f9ffu32 as i32);
    pub const reactorPurple2: Color = Color::from_rgba8888(0x8a73c6ffu32 as i32);
    pub const spore: Color = Color::from_rgba8888(0x7457ceffu32 as i32);
    pub const shield: Color = with_a(Color::from_rgba8888(0xffd37fffu32 as i32), 0.7);
    pub const bulletYellow: Color = Color::from_rgba8888(0xfff8e8ffu32 as i32);
    pub const bulletYellowBack: Color = Color::from_rgba8888(0xf9c27affu32 as i32);
    pub const darkMetal: Color = Color::from_rgba8888(0x6e7080ffu32 as i32);
    pub const darkerMetal: Color = Color::from_rgba8888(0x565666ffu32 as i32);
    pub const darkestMetal: Color = Color::from_rgba8888(0x38393fffu32 as i32);
    pub const missileYellow: Color = Color::from_rgba8888(0xffd2aeffu32 as i32);
    pub const missileYellowBack: Color = Color::from_rgba8888(0xe58956ffu32 as i32);
    pub const meltdownHit: Color = Color::from_rgba8888(0xffb98bffu32 as i32);
    pub const plastaniumBack: Color = Color::from_rgba8888(0xd8d97fffu32 as i32);
    pub const plastaniumFront: Color = Color::from_rgba8888(0xfffac6ffu32 as i32);
    pub const lightFlame: Color = Color::from_rgba8888(0xffdd55ffu32 as i32);
    pub const darkFlame: Color = Color::from_rgba8888(0xdb401cffu32 as i32);
    pub const lightPyraFlame: Color = Color::from_rgba8888(0xffb855ffu32 as i32);
    pub const darkPyraFlame: Color = Color::from_rgba8888(0xdb661cffu32 as i32);
    pub const turretHeat: Color = Color::from_rgba8888(0xab3400ffu32 as i32);
    pub const lightOrange: Color = Color::from_rgba8888(0xf68021ffu32 as i32);
    pub const lightishOrange: Color = Color::from_rgba8888(0xf8ad42ffu32 as i32);
    pub const lighterOrange: Color = Color::from_rgba8888(0xf6e096ffu32 as i32);
    pub const lightishGray: Color = Color::from_rgba8888(0xa2a2a2ffu32 as i32);
    pub const darkishGray: Color = Color::rgbaf(0.3, 0.3, 0.3, 1.0);
    pub const darkerGray: Color = Color::rgbaf(0.2, 0.2, 0.2, 1.0);
    pub const darkestGray: Color = Color::rgbaf(0.1, 0.1, 0.1, 1.0);
    pub const darkestestGray: Color = Color::rgbaf(0.05, 0.05, 0.05, 1.0);
    pub const shadow: Color = Color::rgbaf(0.0, 0.0, 0.0, 0.22);
    pub const ammo: Color = Color::from_rgba8888(0xff8947ffu32 as i32);
    pub const rubble: Color = Color::from_rgba8888(0x1c1817ffu32 as i32);
    pub const boostTo: Color = Color::from_rgba8888(0xffad4dffu32 as i32);
    pub const boostFrom: Color = Color::from_rgba8888(0xff7f57ffu32 as i32);
    pub const lancerLaser: Color = Color::from_rgba8888(0xa9d8ffffu32 as i32);
    pub const stoneGray: Color = Color::from_rgba8888(0x8f8f8fffu32 as i32);
    pub const engine: Color = Color::from_rgba8888(0xffbb64ffu32 as i32);
    pub const yellowBoltFront: Color = Color::from_rgba8888(0xffd27effu32 as i32);
    pub const health: Color = Color::from_rgba8888(0xff341cffu32 as i32);
    pub const heal: Color = Color::from_rgba8888(0x98ffa9ffu32 as i32);
    pub const bar: Color = Color::slate;
    pub const accent: Color = Color::from_rgba8888(0xffd37fffu32 as i32);
    pub const stat: Color = Color::from_rgba8888(0xffd37fffu32 as i32);
    pub const negativeStat: Color = Color::from_rgba8888(0xe55454ffu32 as i32);
    pub const gray: Color = Color::from_rgba8888(0x454545ffu32 as i32);
    pub const metalGrayDark: Color = Color::from_rgba8888(0x6e7080ffu32 as i32);
    pub const accentBack: Color = Color::from_rgba8888(0xd4816bffu32 as i32);
    pub const place: Color = Color::from_rgba8888(0x6335f8ffu32 as i32);
    pub const remove: Color = Color::from_rgba8888(0xe55454ffu32 as i32);
    pub const noplace: Color = Color::from_rgba8888(0xffa697ffu32 as i32);
    pub const removeBack: Color = Color::from_rgba8888(0xa73e3effu32 as i32);
    pub const placeRotate: Color = Pal::accent;
    pub const breakInvalid: Color = Color::from_rgba8888(0xd44b3dffu32 as i32);
    pub const range: Color = Color::from_rgba8888(0xf4ba6effu32 as i32);
    pub const power: Color = Color::from_rgba8888(0xfbad67ffu32 as i32);
    pub const powerBar: Color = Color::from_rgba8888(0xec7b4cffu32 as i32);
    pub const powerLight: Color = Color::from_rgba8888(0xfbd367ffu32 as i32);
    pub const placing: Color = Pal::accent;
    pub const unitFront: Color = Color::from_rgba8888(0xffa665ffu32 as i32);
    pub const unitBack: Color = Color::from_rgba8888(0xd06b53ffu32 as i32);
    pub const lightTrail: Color = Color::from_rgba8888(0xffe2a9ffu32 as i32);
    pub const surge: Color = Color::from_rgba8888(0xf3e979ffu32 as i32);
    pub const plastanium: Color = Color::from_rgba8888(0xa1b46effu32 as i32);
    pub const redSpark: Color = Color::from_rgba8888(0xfbb97fffu32 as i32);
    pub const orangeSpark: Color = Color::from_rgba8888(0xd2b29cffu32 as i32);
    pub const redDust: Color = Color::from_rgba8888(0xffa480ffu32 as i32);
    pub const redderDust: Color = Color::from_rgba8888(0xff7b69ffu32 as i32);
    pub const plasticSmoke: Color = Color::from_rgba8888(0xf1e479ffu32 as i32);
    pub const adminChat: Color = Color::from_rgba8888(0xff4000ffu32 as i32);
    pub const neoplasmOutline: Color = Color::from_rgba8888(0x2e191dffu32 as i32);
    pub const neoplasm1: Color = Color::from_rgba8888(0xf98f4affu32 as i32);
    pub const neoplasmMid: Color = Color::from_rgba8888(0xe05438ffu32 as i32);
    pub const neoplasm2: Color = Color::from_rgba8888(0x9e172cffu32 as i32);
    pub const neoplasmAcid: Color = Color::from_rgba8888(0x8ead44ffu32 as i32);
    pub const neoplasmAcidGlow: Color = Color::from_rgba8888(0x68e43effu32 as i32);
    pub const logicBlocks: Color = Color::from_rgba8888(0xd4816bffu32 as i32);
    pub const logicControl: Color = Color::from_rgba8888(0x6bb2b2ffu32 as i32);
    pub const logicOperations: Color = Color::from_rgba8888(0x877badffu32 as i32);
    pub const logicIo: Color = Color::from_rgba8888(0xa08a8affu32 as i32);
    pub const logicUnits: Color = Color::from_rgba8888(0xc7b59dffu32 as i32);
    pub const logicWorld: Color = Color::from_rgba8888(0x6b84d4ffu32 as i32);
    pub const berylShot: Color = Color::from_rgba8888(0xb1dd7effu32 as i32);
    pub const tungstenShot: Color = Color::from_rgba8888(0x768a9affu32 as i32);
    pub const plasticBurn: Color = Color::from_rgba8888(0xe9ead3ffu32 as i32);
    pub const muddy: Color = Color::from_rgba8888(0x432722ffu32 as i32);
    pub const redLight: Color = Color::from_rgba8888(0xfeb380ffu32 as i32);
    pub const slagOrange: Color = Color::from_rgba8888(0xffa166ffu32 as i32);
    pub const techBlue: Color = Color::from_rgba8888(0x8ca9e8ffu32 as i32);
    pub const vent: Color = Color::from_rgba8888(0x6b4e4effu32 as i32);
    pub const vent2: Color = Color::from_rgba8888(0x3b2a2affu32 as i32);
    pub const copperAmmoFront: Color = Color::from_rgba8888(0xeac1a8ffu32 as i32);
    pub const copperAmmoBack: Color = Color::from_rgba8888(0xd39169ffu32 as i32);
    pub const graphiteAmmoBack: Color = Color::from_rgba8888(0x7d89d8ffu32 as i32);
    pub const graphiteAmmoFront: Color = Color::from_rgba8888(0xdae1eeffu32 as i32);
    pub const siliconAmmoBack: Color = Color::from_rgba8888(0x707594ffu32 as i32);
    pub const siliconAmmoFront: Color = Color::from_rgba8888(0x999ba0ffu32 as i32);
    pub const glassAmmoBack: Color = Color::from_rgba8888(0xb9c9dfffu32 as i32);
    pub const glassAmmoFront: Color = Color::from_rgba8888(0xffffffffu32 as i32);
    pub const scrapAmmoFront: Color = Color::from_rgba8888(0xf5e0ccffu32 as i32);
    pub const scrapAmmoBack: Color = Color::from_rgba8888(0xd8887effu32 as i32);
    pub const surgeAmmoFront: Color = Color::white;
    pub const surgeAmmoBack: Color = Pal::surge;
    pub const blastAmmoBack: Color = Color::from_rgba8888(0xe9665bffu32 as i32);
    pub const blastAmmoFront: Color = Color::from_rgba8888(0xeeab89ffu32 as i32);
    pub const thoriumAmmoBack: Color = Color::from_rgba8888(0xf595beffu32 as i32);
    pub const thoriumAmmoFront: Color = Color::white;
}

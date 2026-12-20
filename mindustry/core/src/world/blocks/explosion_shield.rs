// port of: Mindustry-160.8/core/src/mindustry/world/blocks/ExplosionShield.java

/// `ExplosionShield`
pub trait ExplosionShield {
    /// @return whether the shield was able to absorb the explosion; this should apply damage to the shield if true is returned.
    /// `absorbExplosion(float x, float y, float damage)`
    fn absorb_explosion(&self, x: f32, y: f32, damage: f32) -> bool;
}

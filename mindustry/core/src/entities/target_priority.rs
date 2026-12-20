// port of: Mindustry-160.8/core/src/mindustry/entities/TargetPriority.java

/// `TargetPriority`
pub struct TargetPriority;

#[allow(non_upper_case_globals)]
impl TargetPriority {
    // nobody cares about walls
    pub const wall: f32 = -3.0;
    // anything that has underBullets gets this priority (it's probably still more important than a wall)
    pub const under: f32 = -2.0;
    // transport infrastructure isn't as important as factories
    pub const transport: f32 = -1.0;
    // most blocks
    pub const base: f32 = 0.0;
    // turrets deal damage so they are more important
    pub const turret: f32 = 1.0;
    // core is always the most important thing to destroy
    pub const core: f32 = 2.0;
}

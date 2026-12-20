// port of: Mindustry-160.8/core/src/mindustry/logic/LogicRule.java

arc_core::java_enum! {
    pub enum LogicRule {
        currentWaveTime,
        waveTimer,
        waves,
        wave,
        waveSpacing,
        waveSending,
        attackMode,
        enemyCoreBuildRadius,
        dropZoneRadius,
        unitCap,
        mapArea,
        lighting,
        canGameOver,
        ambientLight,
        unitLight,
        solarMultiplier,
        dragMultiplier,
        ban,
        unban,
        pauseDisabled,
        musicVolume,
        buildSpeed,
        unitHealth,
        unitBuildSpeed,
        unitMineSpeed,
        unitCost,
        unitDamage,
        blockHealth,
        blockDamage,
        rtsMinWeight,
        rtsMinSquad,
    }
}

impl LogicRule {
    /// `all`
    pub const all: &'static [LogicRule] = <LogicRule as arc_core::rt::java::JavaEnum>::ALL;
}

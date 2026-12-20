// port of: Mindustry-160.8/core/src/mindustry/world/meta/Stat.java

//! Describes one type of stat for content.
//!
//! Port notes: instances are leaked (`&'static Stat`, compared by identity); the constants are `Stat::health()` etc.

use std::cmp::Ordering;
use std::fmt;

use arc_core::core::Core;
use arc_core::rt::global::Global;

use crate::world::meta::stat_cat::StatCat;

static ALL: Global<Vec<&'static Stat>> = Global::lazy(Vec::new);

pub struct Stat {
    pub category: &'static StatCat,
    pub name: String,
    pub id: i32,
}

impl Stat {
    /// `all`
    pub fn all() -> &'static Vec<&'static Stat> {
        ALL.get()
    }

    /// `Stat(String name, StatCat category)`
    pub fn new_category(name: &str, category: &'static StatCat) -> &'static Stat {
        let all = ALL.get();
        let stat: &'static Stat = Box::leak(Box::new(Stat { category, name: name.to_string(), id: all.len() as i32 }));
        all.push(stat);
        stat
    }

    /// `Stat(String name)`
    pub fn new(name: &str) -> &'static Stat {
        Self::new_category(name, StatCat::general())
    }

    pub fn localized(&self) -> String {
        Core::bundle().get(&format!("stat.{}", self.name.to_lowercase()))
    }

    /// `compareTo(Stat o)`
    pub fn compare_to(&self, o: &Stat) -> i32 {
        self.id - o.id
    }
}

impl PartialEq for Stat {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for Stat {}

impl PartialOrd for Stat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Stat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compare_to(other).cmp(&0)
    }
}

impl fmt::Display for Stat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl fmt::Debug for Stat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

arc_core::java_statics! {
    Stat {
        health = Stat::new("health"),
        armor = Stat::new("armor"),
        size = Stat::new("size"),
        displaySize = Stat::new("displaySize"),
        buildTime = Stat::new("buildTime"),
        buildCost = Stat::new("buildCost"),
        memoryCapacity = Stat::new("memoryCapacity"),
        explosiveness = Stat::new("explosiveness"),
        flammability = Stat::new("flammability"),
        radioactivity = Stat::new("radioactivity"),
        charge = Stat::new("charge"),
        heatCapacity = Stat::new("heatCapacity"),
        viscosity = Stat::new("viscosity"),
        temperature = Stat::new("temperature"),
        flying = Stat::new("flying"),
        speed = Stat::new("speed"),
        buildSpeed = Stat::new("buildSpeed"),
        mineSpeed = Stat::new("mineSpeed"),
        mineTier = Stat::new("mineTier"),
        payloadCapacity = Stat::new("payloadCapacity"),
        baseDeflectChance = Stat::new("baseDeflectChance"),
        lightningChance = Stat::new("lightningChance"),
        lightningDamage = Stat::new("lightningDamage"),
        abilities = Stat::new("abilities"),
        canBoost = Stat::new("canBoost"),
        boostingSpeed = Stat::new("boostingspeed"),
        maxUnits = Stat::new("maxUnits"),
        damageMultiplier = Stat::new("damageMultiplier"),
        healthMultiplier = Stat::new("healthMultiplier"),
        speedMultiplier = Stat::new("speedMultiplier"),
        reloadMultiplier = Stat::new("reloadMultiplier"),
        buildSpeedMultiplier = Stat::new("buildSpeedMultiplier"),
        reactive = Stat::new("reactive"),
        healing = Stat::new("healing"),
        immunities = Stat::new("immunities"),
        itemCapacity = Stat::new_category("itemCapacity", StatCat::items()),
        itemsMoved = Stat::new_category("itemsMoved", StatCat::items()),
        launchTime = Stat::new_category("launchTime", StatCat::items()),
        maxConsecutive = Stat::new_category("maxConsecutive", StatCat::items()),
        liquidCapacity = Stat::new_category("liquidCapacity", StatCat::liquids()),
        powerCapacity = Stat::new_category("powerCapacity", StatCat::power()),
        powerUse = Stat::new_category("powerUse", StatCat::power()),
        powerDamage = Stat::new_category("powerDamage", StatCat::power()),
        powerRange = Stat::new_category("powerRange", StatCat::power()),
        powerConnections = Stat::new_category("powerConnections", StatCat::power()),
        basePowerGeneration = Stat::new_category("basePowerGeneration", StatCat::power()),
        meltdownTime = Stat::new_category("meltdownTime", StatCat::power()),
        warmupTime = Stat::new_category("warmupTime", StatCat::power()),
        tiles = Stat::new_category("tiles", StatCat::crafting()),
        input = Stat::new_category("input", StatCat::crafting()),
        output = Stat::new_category("output", StatCat::crafting()),
        productionTime = Stat::new_category("productionTime", StatCat::crafting()),
        maxEfficiency = Stat::new_category("maxEfficiency", StatCat::crafting()),
        drillTier = Stat::new_category("drillTier", StatCat::crafting()),
        drillSpeed = Stat::new_category("drillSpeed", StatCat::crafting()),
        linkRange = Stat::new_category("linkRange", StatCat::crafting()),
        instructions = Stat::new_category("instructions", StatCat::crafting()),
        weapons = Stat::new_category("weapons", StatCat::function()),
        bullet = Stat::new_category("bullet", StatCat::function()),
        speedIncrease = Stat::new_category("speedIncrease", StatCat::function()),
        repairTime = Stat::new_category("repairTime", StatCat::function()),
        repairSpeed = Stat::new_category("repairSpeed", StatCat::function()),
        range = Stat::new_category("range", StatCat::function()),
        shootRange = Stat::new_category("shootRange", StatCat::function()),
        inaccuracy = Stat::new_category("inaccuracy", StatCat::function()),
        shots = Stat::new_category("shots", StatCat::function()),
        reload = Stat::new_category("reload", StatCat::function()),
        crushDamage = Stat::new_category("crushDamage", StatCat::function()),
        legSplashDamage = Stat::new_category("legSplashDamage", StatCat::function()),
        targetsAir = Stat::new_category("targetsAir", StatCat::function()),
        targetsGround = Stat::new_category("targetsGround", StatCat::function()),
        damage = Stat::new_category("damage", StatCat::function()),
        status = Stat::new_category("status", StatCat::function()),
        frequency = Stat::new_category("frequency", StatCat::function()),
        ammo = Stat::new_category("ammo", StatCat::function()),
        ammoCapacity = Stat::new_category("ammoCapacity", StatCat::function()),
        ammoUse = Stat::new_category("ammoUse", StatCat::function()),
        shieldHealth = Stat::new_category("shieldHealth", StatCat::function()),
        cooldownTime = Stat::new_category("cooldownTime", StatCat::function()),
        regenerationRate = Stat::new_category("regenerationRate", StatCat::function()),
        activationTime = Stat::new_category("activationTime", StatCat::function()),
        moduleTier = Stat::new_category("moduletier", StatCat::function()),
        unitType = Stat::new_category("unittype", StatCat::function()),
        receiveRate = Stat::new_category("receiveRate", StatCat::function()),
        booster = Stat::new_category("booster", StatCat::optional()),
        boostEffect = Stat::new_category("boostEffect", StatCat::optional()),
        affinities = Stat::new_category("affinities", StatCat::optional()),
        opposites = Stat::new_category("opposites", StatCat::optional()),
    }
}

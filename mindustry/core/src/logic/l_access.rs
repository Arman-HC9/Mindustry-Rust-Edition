// port of: Mindustry-160.8/core/src/mindustry/logic/LAccess.java

//! Setter/getter enum for logic-controlled objects.
//!
//! Port notes: `params`/`isObj` are methods; `privileged` is a mutable field of the constants (a table here).

use arc_core::rt::global::Global;

arc_core::java_enum! {
    pub enum LAccess {
        totalItems,
        firstItem,
        totalLiquids,
        totalPower,
        itemCapacity,
        liquidCapacity,
        powerCapacity,
        powerNetStored,
        powerNetCapacity,
        powerNetIn,
        powerNetOut,
        ammo,
        ammoCapacity,
        currentAmmoType,
        memoryCapacity,
        health,
        maxHealth,
        heat,
        shield,
        armor,
        efficiency,
        progress,
        timescale,
        rotation,
        x,
        y,
        velocityX,
        velocityY,
        shootX,
        shootY,
        cameraX,
        cameraY,
        cameraWidth,
        cameraHeight,
        displayWidth,
        displayHeight,
        bufferSize,
        operations,
        size,
        solid,
        dead,
        range,
        shooting,
        boosting,
        mineX,
        mineY,
        mining,
        buildX,
        buildY,
        pingX,
        pingY,
        pingText,
        building,
        breaking,
        speed,
        team,
        r#type,
        flag,
        flying,
        controlled,
        controller,
        name,
        payloadCount,
        payloadType,
        totalPayload,
        payloadCapacity,
        maxUnits,
        id,
        selectedBlock,
        selectedRotation,
        bulletLifetime,
        bulletTime,
        //values with parameters are considered controllable
        enabled,
        shoot,
        shootp,
        config,
        color,
    }
}

const PRIVILEGED_ACCESS: &[LAccess] = &[LAccess::cameraX, LAccess::cameraY, LAccess::cameraWidth, LAccess::cameraHeight];

static PRIVILEGED: Global<Vec<bool>> = Global::lazy(|| {
    let mut v = vec![false; LAccess::all.len()];
    //static block: privilegedAccess.each(l -> l.privileged = privilegedAccess.contains(l))
    for l in PRIVILEGED_ACCESS {
        v[l.ordinal() as usize] = PRIVILEGED_ACCESS.contains(l);
    }
    v
});

impl LAccess {
    pub const all: &'static [LAccess] = <LAccess as arc_core::rt::java::JavaEnum>::ALL;

    pub const settable: &'static [LAccess] = &[
        LAccess::x,
        LAccess::y,
        LAccess::velocityX,
        LAccess::velocityY,
        LAccess::rotation,
        LAccess::speed,
        LAccess::armor,
        LAccess::health,
        LAccess::shield,
        LAccess::team,
        LAccess::flag,
        LAccess::totalPower,
        LAccess::payloadType,
        LAccess::bulletTime,
        LAccess::bulletLifetime,
    ];

    /// `params`
    pub fn params(self) -> &'static [&'static str] {
        match self {
            LAccess::enabled => &["to"],
            LAccess::shoot => &["x", "y", "shoot"],
            LAccess::shootp => &["unit", "shoot"],
            LAccess::config => &["to"],
            LAccess::color => &["to"],
            _ => &[],
        }
    }

    /// `isObj`
    pub fn is_obj(self) -> bool {
        matches!(self, LAccess::shootp | LAccess::config)
    }

    /// `privileged`
    pub fn privileged(self) -> bool {
        PRIVILEGED.get()[self.ordinal() as usize]
    }

    pub fn set_privileged(self, value: bool) {
        PRIVILEGED.get()[self.ordinal() as usize] = value;
    }

    /// `senseable`
    pub fn senseable() -> Vec<LAccess> {
        Self::all.iter().copied().filter(|t| t.params().len() <= 1 && !PRIVILEGED_ACCESS.contains(t)).collect()
    }

    /// `senseablePrivileged`
    pub fn senseable_privileged() -> Vec<LAccess> {
        Self::all.iter().copied().filter(|t| t.params().len() <= 1).collect()
    }

    /// `controls`
    pub fn controls() -> Vec<LAccess> {
        Self::all.iter().copied().filter(|t| !t.params().is_empty()).collect()
    }
}

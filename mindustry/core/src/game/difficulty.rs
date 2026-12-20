// port of: Mindustry-160.8/core/src/mindustry/game/Difficulty.java

//! Port notes: the multipliers are public mutable fields of the Java constants; they live in a per-constant table and
//! are read with `enemy_health_multiplier()` and written with `set_enemy_health_multiplier(..)`.

use arc_core::core::Core;
use arc_core::rt::global::Global;
use arc_core::rt::message_format::FmtArg;

arc_core::java_enum! {
    pub enum Difficulty {
        casual,
        easy,
        normal,
        hard,
        eradication,
    }
}

/// `enemyHealthMultiplier, enemySpawnMultiplier, waveTimeMultiplier` of each constant.
static FIELDS: Global<[[f32; 3]; 5]> = Global::lazy(|| {
    [[0.5, 0.5, 2.0], [1.0, 0.75, 1.5], [1.0, 1.0, 1.0], [1.25, 1.5, 0.8], [1.5, 2.0, 0.6]]
});

impl Difficulty {
    /// `all`
    pub const all: &'static [Difficulty] = <Difficulty as arc_core::rt::java::JavaEnum>::ALL;

    pub fn enemy_health_multiplier(self) -> f32 {
        FIELDS.get()[self as usize][0]
    }

    pub fn set_enemy_health_multiplier(self, value: f32) {
        FIELDS.get()[self as usize][0] = value;
    }

    pub fn enemy_spawn_multiplier(self) -> f32 {
        FIELDS.get()[self as usize][1]
    }

    pub fn set_enemy_spawn_multiplier(self, value: f32) {
        FIELDS.get()[self as usize][1] = value;
    }

    pub fn wave_time_multiplier(self) -> f32 {
        FIELDS.get()[self as usize][2]
    }

    pub fn set_wave_time_multiplier(self, value: f32) {
        FIELDS.get()[self as usize][2] = value;
    }

    pub fn info(self) -> String {
        let b = Core::bundle();
        let res = format!(
            "{}{}{}",
            if self.enemy_health_multiplier() == 1.0 {
                String::new()
            } else {
                b.format("difficulty.enemyHealthMultiplier", &[FmtArg::from(percent_stat(self.enemy_health_multiplier()))]) + "\n"
            },
            if self.enemy_spawn_multiplier() == 1.0 {
                String::new()
            } else {
                b.format("difficulty.enemySpawnMultiplier", &[FmtArg::from(percent_stat(self.enemy_spawn_multiplier()))]) + "\n"
            },
            if self.wave_time_multiplier() == 1.0 {
                String::new()
            } else {
                b.format("difficulty.waveTimeMultiplier", &[FmtArg::from(percent_stat_neg(self.wave_time_multiplier()))]) + "\n"
            },
        );
        if res.is_empty() { b.get("difficulty.nomodifiers") } else { res }
    }

    pub fn localized(self) -> String {
        Core::bundle().get(&format!("difficulty.{}", self.name()))
    }
}

fn percent_stat(val: f32) -> String {
    let v = (val * 100.0 - 100.0) as i32;
    format!("{}{v}%[]", if v > 0 { "[negstat]+" } else { "[stat]" })
}

fn percent_stat_neg(val: f32) -> String {
    let v = (val * 100.0 - 100.0) as i32;
    format!("{}{v}%[]", if v > 0 { "[stat]+" } else { "[negstat]" })
}

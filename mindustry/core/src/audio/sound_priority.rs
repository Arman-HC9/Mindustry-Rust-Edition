// port of: Mindustry-160.8/core/src/mindustry/audio/SoundPriority.java

//! Sets up priorities and groups for various sounds.
//!
//! Port notes: `init` takes the UI bus (`Vars.control.sound.uiBus` in Java: `Control` is not ported yet).

use std::cell::Cell;
use std::sync::Arc;

use arc_core::audio::audio_bus::AudioBus;
use arc_core::audio::audio_source::AudioSource;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;

use crate::gen_::Sounds;

thread_local! {
    static LAST_GROUP: Cell<i32> = const { Cell::new(1) };
}

/// `SoundPriority`
pub struct SoundPriority;

impl SoundPriority {
    /// `init()`
    pub fn init(ui_bus: &Arc<AudioBus>) {
        // launching should not get interrupted by the loading screen
        Sounds::coreLaunch().set_bus(Some(ui_bus.clone()));

        Self::max(7, &[Sounds::beamPlasma(), Sounds::shootMeltdown(), Sounds::beamMeltdown()]);

        // priority 3: absolutely do not interrupt these
        Self::set(3.0, &[Sounds::acceleratorLaunch(), Sounds::acceleratorCharge(), Sounds::coreLand(), Sounds::coreLaunch()]);

        // priority 2: long weapon loops and big explosions
        Self::set(
            2.0,
            &[
                Sounds::beamMeltdown(),
                Sounds::beamLustre(),
                Sounds::beamPlasma(),
                Sounds::explosionReactor(),
                Sounds::explosionReactor2(),
                Sounds::explosionReactorNeoplasm(),
                Sounds::explosionCore(),
                Sounds::blockExplodeElectricBig(),
                Sounds::blockExplodeExplosive(),
                Sounds::blockExplodeExplosiveAlt(),
            ],
        );

        // priority 1.5: big weapon sounds, not loops
        Self::set(
            1.5,
            &[
                Sounds::shootMeltdown(),
                Sounds::shootSublimate(),
                Sounds::shootForeshadow(),
                Sounds::shootConquer(),
                Sounds::shootCorvus(),
                Sounds::chargeCorvus(),
                Sounds::chargeVela(),
                Sounds::chargeLancer(),
                Sounds::shootReign(),
                Sounds::shootEclipse(),
                Sounds::shootArtillerySapBig(),
                Sounds::shootToxopidShotgun(),
                Sounds::beamPlasmaSmall(),
                Sounds::shootNavanax(),
                Sounds::explosionNavanax(),
            ],
        );

        // priority 1: ambient noises
        Self::set(
            1.0,
            &[
                Sounds::loopConveyor(),
                Sounds::loopSmelter(),
                Sounds::loopDrill(),
                Sounds::loopExtract(),
                Sounds::loopFlux(),
                Sounds::loopHum(),
                Sounds::loopBio(),
                Sounds::loopTech(),
                Sounds::loopUnitBuilding(),
            ],
        );

        // very loud
        Sounds::shootLancer().set_max_concurrent(5);

        Self::same_group(&[Sounds::shootFlame(), Sounds::shootFlamePlasma()]);
        Self::same_group(&[Sounds::shootMissile(), Sounds::shootMissileShort(), Sounds::shootMissilePlasmaShort()]);
        Self::same_group(&[Sounds::shootArc(), Sounds::shootPulsar()]);

        let mut all = arc_core::struct_::seq::Seq::new();
        Core::assets().get_all(arc_core::assets::asset_descriptor::AssetType::of::<Arc<Sound>>(), &mut all);
        for sound in all.iter() {
            if let Ok(sound) = sound.clone().downcast::<Arc<Sound>>() {
                sound.set_min_concurrent_interrupt_fraction(0.25, 0.5);
            }
        }

        Sounds::mechStepSmall().set_min_concurrent_interrupt(0.5);
        Sounds::mechStep().set_min_concurrent_interrupt(0.5);
        Sounds::walkerStep().set_min_concurrent_interrupt(0.6);
        Sounds::mechStepHeavy().set_min_concurrent_interrupt(0.6);

        Sounds::shieldHit().set_max_concurrent(4);

        Self::max(5, &[Sounds::mechStep(), Sounds::mechStepHeavy(), Sounds::walkerStep(), Sounds::walkerStepSmall(), Sounds::walkerStepTiny()]);

        // repair sounds are lower priority and generally not important
        Self::set(-1.0, &[Sounds::blockHeal(), Sounds::healWave()]);

        // step sounds are low priority
        Self::set(-2.0, &[Sounds::mechStep(), Sounds::mechStepHeavy(), Sounds::walkerStep(), Sounds::walkerStepSmall(), Sounds::walkerStepTiny(), Sounds::mechStepSmall()]);

        Sounds::explosionCore().set_falloff_offset(100.0);
        Sounds::blockExplodeElectricBig().set_falloff_offset(70.0);
    }

    /// `max(int max, Sound... sounds)`
    fn max(max: i32, sounds: &[Arc<Sound>]) {
        for s in sounds {
            s.set_max_concurrent(max);
        }
    }

    /// `sameGroup(Sound... sounds)`
    fn same_group(sounds: &[Arc<Sound>]) {
        let id = LAST_GROUP.with(|g| {
            let v = g.get();
            g.set(v + 1);
            v
        });
        for s in sounds {
            s.set_concurrent_group(id);
        }
    }

    /// `set(float value, Sound... sounds)`
    fn set(value: f32, sounds: &[Arc<Sound>]) {
        for s in sounds {
            s.set_priority(value);
        }
    }
}

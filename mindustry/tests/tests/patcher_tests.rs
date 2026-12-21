// port of: Mindustry-160.8/tests/src/test/java/PatcherTests.java

use std::cell::RefCell;
use std::rc::Rc;

use mindustry::ai::unit_command::UnitCommand;
use mindustry::content::blocks::Blocks;
use mindustry::content::items::Items;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::ctype::content::{same, ContentT};
use mindustry::entities::abilities::move_effect_ability::MoveEffectAbility;
use mindustry::entities::abilities::shield_arc_ability::ShieldArcAbility;
use mindustry::entities::bullet::bullet_type::BulletTypeT;
use mindustry::entities::bullet::lightning_bullet_type::LightningBulletType;
use mindustry::entities::bullet::rail_bullet_type::RailBulletType;
use mindustry::mod_::data::data_asset::DataAssetRef;
use mindustry::mod_::data::patch_asset::PatchAsset;
use mindustry::type_::item_stack::ItemStack;
use mindustry::type_::unit_type::UnitTypeT;
use mindustry::vars::Vars;
use mindustry::world::blocks::defense::turrets::item_turret::ItemTurret;
use mindustry::world::blocks::environment::floor::Floor;
use mindustry::world::blocks::production::drill::Drill;
use mindustry::world::blocks::production::generic_crafter::GenericCrafter;
use mindustry::world::blocks::units::reconstructor::Reconstructor;
use mindustry::world::blocks::units::unit_factory::UnitFactory;
use mindustry::world::consumers::consume_items::ConsumeItems;
use mindustry::world::meta::attribute::Attribute;
use mindustry::world::meta::block_flag::BlockFlag;
use mindustry::world::meta::stat::Stat;
use mindustry::world::meta::stat_cat::StatCat;
use mindustry_tests::launch_application;

fn apply(patches: &[&str]) {
    let assets: Vec<DataAssetRef> = patches.iter().map(|p| Rc::new(RefCell::new(PatchAsset::new(p))) as DataAssetRef).collect();
    Vars::state().data.load(assets);
}

fn warnings() -> Vec<String> {
    Vars::state().data.get_patches()[0].borrow().as_any().downcast_ref::<PatchAsset>().unwrap().warnings.clone()
}

fn assert_no_warnings() {
    assert_eq!(Vec::<String>::new(), warnings());
}

fn reset() {
    Vars::logic().reset();
}

fn class<T: 'static>(c: &'static dyn ContentT) -> &'static T {
    c.find_class::<T>().expect("ClassCastException")
}

fn dagger() -> &'static dyn UnitTypeT {
    UnitTypes::dagger()
}

fn unit_factory_plans() {
    for value in [
        r#"
    block.ground-factory.plans.+: {
        unit: flare
        requirements: [surge-alloy/10]
        time: 100
    }
    "#,
        r#"
    block: {
        ground-factory: {
            plans.+: {
                unit: flare
                requirements: [surge-alloy/10]
                time: 100
            }
        }
    }
    "#,
    ] {
        apply(&[value]);
        let factory = class::<UnitFactory>(Blocks::ground_factory());
        let find = || factory.plans.borrow().iter().find(|p| p.unit.is_some_and(|u| same(u, UnitTypes::flare()))).cloned();

        let plan = find().expect("A plan for flares must have been added.");
        assert_eq!(1, plan.requirements.len());
        assert!(same(plan.requirements[0].item, Items::surge_alloy()) && plan.requirements[0].amount == 10);
        assert_eq!(100.0, plan.time);

        reset();
        assert!(find().is_none());
    }
}

fn upgrades(r: &Reconstructor) -> Vec<Vec<String>> {
    r.upgrades.borrow().iter().map(|pair| pair.iter().map(|u| u.name.clone()).collect()).collect()
}

fn consumed_items(r: &Reconstructor) -> Vec<(String, i32)> {
    let c = r.find_consumer(|c| c.as_any().is::<ConsumeItems>()).expect("ConsumeItems");
    c.as_any().downcast_ref::<ConsumeItems>().unwrap().items.borrow().iter().map(|s| (s.item.name.clone(), s.amount)).collect()
}

fn reconstructor_plans() {
    let reconstructor = class::<Reconstructor>(Blocks::additive_reconstructor());
    let (prev, prev_consumes) = (upgrades(reconstructor), consumed_items(reconstructor));

    apply(&[r#"
        block.additive-reconstructor.upgrades: [[dagger, flare]]
        block.additive-reconstructor.consumes: {
            remove: items
            items: [surge-alloy/10, copper/20]
        }
        "#]);

    assert_no_warnings();
    assert_eq!(vec!["dagger", "flare"], upgrades(reconstructor)[0]);
    assert_eq!(vec![("surge-alloy".to_string(), 10), ("copper".to_string(), 20)], consumed_items(reconstructor));

    reset();

    assert_eq!(prev, upgrades(reconstructor));
    assert_eq!(prev_consumes, consumed_items(reconstructor));
}

fn reconstructor_plans_edit_specific() {
    let reconstructor = class::<Reconstructor>(Blocks::additive_reconstructor());
    let prev = upgrades(reconstructor);

    apply(&["block.additive-reconstructor.upgrades.1: [dagger, flare]"]);
    assert_no_warnings();
    assert_eq!(vec!["dagger", "flare"], upgrades(reconstructor)[1]);

    reset();
    assert_eq!(prev, upgrades(reconstructor));
}

fn reconstructor_plans_add() {
    let reconstructor = class::<Reconstructor>(Blocks::additive_reconstructor());
    let prev = upgrades(reconstructor);

    apply(&["block.additive-reconstructor.upgrades.+: [[dagger, flare]]"]);
    assert_no_warnings();
    assert_eq!(&vec!["dagger", "flare"], upgrades(reconstructor).last().unwrap());

    reset();
    assert_eq!(prev, upgrades(reconstructor));
}

fn consume_apply() {
    apply(&["block.conveyor.consumes: {power: 1}"]);
    let conveyor = Blocks::conveyor();

    assert_no_warnings();
    assert!(conveyor.has_power.get());
    assert!(conveyor.cons_power.get().is_some());
    assert_eq!(1, conveyor.consumers.borrow().len());

    reset();

    assert!(!conveyor.has_power.get());
    assert!(conveyor.cons_power.get().is_none());
    assert_eq!(0, conveyor.consumers.borrow().len());
}

fn has_charge_stat() -> bool {
    let mut stats = dagger().stats.borrow_mut();
    let map = stats.to_map();
    map.get(&StatCat::general()).is_some_and(|m| m.get(&Stat::charge()).is_some())
}

fn unit_weapons() {
    dagger().stats.borrow_mut().add_float(Stat::charge(), 999.0);
    assert!(has_charge_stat());

    apply(&[r#"
        unit.dagger.weapons.+: {
            name: navanax-weapon
            bullet: {
                type: LightningBulletType
                lightningLength: 999
            }
        }
        "#]);

    assert_no_warnings();
    {
        let weapons = dagger().weapons.borrow();
        assert_eq!(3, weapons.len());
        assert_eq!("navanax-weapon", *weapons[2].name.borrow());
        let bullet: &'static dyn BulletTypeT = weapons[2].bullet.get().unwrap();
        assert!((bullet as &dyn ContentT).find_class::<LightningBulletType>().is_some());
        assert_eq!(999, bullet.lightning_length.get());
    }

    reset();
    assert!(!has_charge_stat());
}

fn unit_weapon_reassign() {
    apply(&[r#"
        unit.dagger.weapons: [
            {
                name: megapoop
                bullet: {
                    type: rail
                    lightningLength: 999
                }
            }
        ]
        "#]);

    {
        let weapons = dagger().weapons.borrow();
        assert_eq!(1, weapons.len());
        assert_eq!("megapoop", *weapons[0].name.borrow());
        let bullet: &'static dyn BulletTypeT = weapons[0].bullet.get().unwrap();
        assert!((bullet as &dyn ContentT).find_class::<RailBulletType>().is_some());
        assert_eq!(999, bullet.lightning_length.get());
    }

    reset();

    assert_eq!(2, dagger().weapons.borrow().len());
    assert_eq!("large-weapon", *dagger().weapons.borrow()[0].name.borrow());
}

fn unit_abilities() {
    apply(&[r#"
        unit.dagger.abilities.+: {
            type: ShieldArcAbility
            max: 1000
        }
        "#]);

    {
        let abilities = dagger().abilities.borrow();
        assert_eq!(1, abilities.len());
        assert_eq!(1000.0, abilities[0].as_any().downcast_ref::<ShieldArcAbility>().expect("ShieldArcAbility").max.get());
    }

    reset();
    assert_eq!(0, dagger().abilities.borrow().len());
}

fn unit_abilities_array() {
    apply(&[r#"
        unit.dagger.abilities.+: [
            {
                type: ShieldArcAbility
                max: 1000
            },
            {
                type: MoveEffectAbility
                amount: 10
            }
        ]
        "#]);

    {
        let abilities = dagger().abilities.borrow();
        assert_eq!(2, abilities.len());
        assert_eq!(1000.0, abilities[0].as_any().downcast_ref::<ShieldArcAbility>().expect("ShieldArcAbility").max.get());
        assert_eq!(10, abilities[1].as_any().downcast_ref::<MoveEffectAbility>().expect("MoveEffectAbility").amount.get());
    }

    reset();
    assert_eq!(0, dagger().abilities.borrow().len());
}

fn unit_type_object() {
    apply(&[r#"
        {
            "name": "object syntax",
            "unit.dagger": {
                "type": "legs"
            }
        }
        "#]);
    assert_no_warnings();
    reset();
}

fn unit_flags_array() {
    let old_length = dagger().target_flags.borrow().len();

    apply(&["unit.dagger.targetFlags.+: [\n shield, drill\n ]"]);
    {
        let flags = dagger().target_flags.borrow();
        assert_eq!(old_length + 2, flags.len());
        assert!(flags[flags.len() - 2] == Some(BlockFlag::shield));
        assert!(flags[flags.len() - 1] == Some(BlockFlag::drill));
    }

    reset();
    assert_eq!(old_length, dagger().target_flags.borrow().len());
}

fn unit_flags() {
    let old_length = dagger().target_flags.borrow().len();

    apply(&["unit.dagger.targetFlags.+: shield"]);
    assert_eq!(old_length + 1, dagger().target_flags.borrow().len());
    assert!(*dagger().target_flags.borrow().last().unwrap() == Some(BlockFlag::shield));

    reset();
    assert_eq!(old_length, dagger().target_flags.borrow().len());
}

fn unit_type() {
    let make = || (dagger().constructor.get().expect("constructor"))();

    apply(&["unit.dagger.type: legs"]);
    assert_eq!(0, warnings().len());
    assert!(make().as_legsc().is_some());

    reset();
    assert!(make().as_mechc().is_some());
}

fn cannot_patch() {
    apply(&["block.conveyor.size: 2"]);
    assert_eq!(1, warnings().len());
    assert_eq!(1, Blocks::conveyor().size.get());
    reset();
}

fn assign_string_to_object() {
    apply(&["unit.dagger.weapons: [\"frog\"]"]);
    assert_eq!(1, warnings().len());
    assert_eq!(2, dagger().weapons.borrow().len());
    reset();
}

fn gibberish() {
    apply(&["}[35209509()jfkjhadsf,\n,,,,,[]\n]{"]);
    assert_eq!(1, warnings().len());
    reset();
}

fn no_id_assign() {
    apply(&["block.router.id: 9231"]);
    assert_eq!(1, warnings().len());
    reset();
}

fn unknown_field_warn() {
    apply(&[r#"
        unit.dagger.weapons.+: {
            bullet: {
                frogs: 99
            }
        }
        unit.dagger.frogs: 10
        "#]);
    assert_eq!(2, warnings().len(), "{:?}", warnings());
    reset();
}

fn object_float_map() {
    apply(&[r#"
        block.mechanical-drill.drillMultipliers: {
            titanium: 2.0
        }

        block.mechanical-drill: {
            drillMultipliers: {
                copper: 3.0
            }
        }
        block.mechanical-drill.drillMultipliers.surge-alloy: 10
        "#]);

    let drill = class::<Drill>(Blocks::mechanical_drill());
    let get = |item| drill.drill_multipliers.borrow().get_or(&item, 0.0);
    assert_no_warnings();
    assert_eq!(2.0, get(Items::titanium()));
    assert_eq!(3.0, get(Items::copper()));
    assert_eq!(10.0, get(Items::surge_alloy()));

    reset();

    assert_eq!(0.0, get(Items::titanium()));
    assert_eq!(0.0, get(Items::surge_alloy()));
}

fn stacks(list: &[ItemStack]) -> Vec<(String, i32)> {
    list.iter().map(|s| (s.item.name.clone(), s.amount)).collect()
}

fn specific_array_requirements() {
    let reqs = stacks(&Blocks::scatter().requirements.borrow());
    apply(&[r#"
        block.scatter.requirements: {
            0: surge-alloy/10
        }
        block.duo.requirements: [titanium/5, surge-alloy/20]
        "#]);

    assert_no_warnings();
    let patched = stacks(&Blocks::scatter().requirements.borrow());
    assert_eq!(("surge-alloy".to_string(), 10), patched[0]);
    assert_eq!(reqs[1], patched[1]);
    assert_eq!(("titanium".to_string(), 5), stacks(&Blocks::duo().requirements.borrow())[0]);

    reset();
    assert_eq!(reqs, stacks(&Blocks::scatter().requirements.borrow()));
}

fn grass(attr: &Attribute) -> f32 {
    class::<Floor>(Blocks::grass()).attributes.borrow_mut().get(attr)
}

fn attributes() {
    apply(&[r#"
        block.grass.attributes: {
            oil: 99
        }
        block.grass.attributes.heat: 77
        "#]);

    assert_no_warnings();
    assert_eq!(99.0, grass(Attribute::oil()));
    assert_eq!(77.0, grass(Attribute::heat()));

    reset();

    assert_eq!(0.0, grass(Attribute::oil()));
    assert_eq!(0.0, grass(Attribute::heat()));
}

fn single_value() {
    for patch in ["block: {\n graphite-press.craftTime: 1\n}", "block: {\n graphite-press: {\n craftTime: 1\n }\n}"] {
        apply(&[patch]);
        assert_no_warnings();
        assert_eq!(1.0, class::<GenericCrafter>(Blocks::graphite_press()).craft_time.get());
        reset();
        assert_eq!(90.0, class::<GenericCrafter>(Blocks::graphite_press()).craft_time.get());
    }
}

fn no_resolution() {
    apply(&["block.conveyor.lastConfig: {\n class: mindustry.ai.Pathfinder\n}"]);
    assert_eq!(1, warnings().len());
    reset();
}

fn set_multi_add() {
    let immune = |e| dagger().immunities.borrow().contains(&e);
    apply(&["unit.dagger.immunities.+: [slow, fast]"]);
    assert_no_warnings();
    assert!(immune(StatusEffects::slow()));
    assert!(immune(StatusEffects::fast()));

    reset();
    assert!(!immune(StatusEffects::slow()));
    assert!(!immune(StatusEffects::fast()));
}

fn ammo_reassign() {
    apply(&[r#"
        block.fuse.ammoTypes: {
          titanium: "-"
          surge-alloy: {
            type: LaserBulletType
            ammoMultiplier: 1
            reloadMultiplier: 0.5
            damage: 100
            colors: ["000000", "ff0000", "ffffff"]
          }
        }
        "#]);

    let fuse = class::<ItemTurret>(Blocks::fuse());
    let find = |item: &'static dyn ContentT| fuse.ammo_types.borrow().iter().find(|(i, _)| same(*i, item)).map(|(_, b)| *b);
    assert_no_warnings();
    assert!(find(Items::titanium()).is_none());
    assert_eq!(100.0, find(Items::surge_alloy()).expect("surge ammo").damage.get());

    reset();
    assert!(find(Items::surge_alloy()).is_none());
    assert!(find(Items::titanium()).is_some());
}

fn index_access() {
    let damage = || dagger().weapons.borrow()[0].bullet.get().unwrap().damage.get();
    let old_damage = damage();
    apply(&["unit.dagger.weapons.0.bullet.damage: 100"]);
    assert_no_warnings();
    assert_eq!(100.0, damage());

    reset();
    assert_eq!(old_damage, damage());
}

fn nested_arrays() {
    let refabricator = class::<Reconstructor>(Blocks::ship_refabricator());
    for patch in [
        r#"{ "block.ship-refabricator.upgrades.0": { "0": "dagger", "1": "mace" } }"#,
        r#"{ "block.ship-refabricator": { "upgrades.0.0": "dagger", "upgrades.0.1": "mace" } }"#,
    ] {
        apply(&[patch]);
        assert_no_warnings();
        assert_eq!(vec!["dagger", "mace"], upgrades(refabricator)[0]);

        reset();
        assert_eq!(vec!["elude", "avert"], upgrades(refabricator)[0]);
    }
}

fn array_multi() {
    let size = || UnitTypes::emanate().weapons.borrow().len();
    let before = size();
    apply(&[r#"
        {"name":"Patch0","unit":{"emanate":{"weapons":{"0":{"type":"Weapon","name":"toxopid-cannon"}},"weapons.+":[{"name":"sei-launcher"}]}}}
        "#]);
    assert_eq!(before + 1, size());

    reset();
    assert_eq!(before, size());
}

fn custom_attribute() {
    let amount = Attribute::all().len();
    apply(&["block.grass.attributes: {\n frogs: 10\n}"]);

    assert!(Attribute::exists("frogs"));
    assert_eq!(amount + 1, Attribute::all().len());
    assert!((grass(Attribute::get("frogs")) - 10.0).abs() < 0.0001);

    reset();
    assert!(!Attribute::exists("frogs"));
    assert_eq!(amount, Attribute::all().len());
}

fn add_weapon() {
    let old_size = UnitTypes::flare().weapons.borrow().len();
    apply(&[r#"
        unit.flare.weapons.+: {
          x: 0
          y: 0
          reload: 10
          bullet: {
            type: LaserBulletType
            damage: 100
          }
        }
        "#]);

    assert_no_warnings();
    assert_eq!(old_size + 1, UnitTypes::flare().weapons.borrow().len());
    assert_eq!(100.0, UnitTypes::flare().weapons.borrow().last().unwrap().bullet.get().unwrap().damage.get());
    reset();
}

fn big_patch() {
    apply(&[r#"
        item: {
        	fissile-matter: {
        	    localizedName: Duo
        		hidden: false
        		fullIcon: duo-preview
        		uiIcon: block-duo-ui
        	}
        }
        block: {
        	pulverizer: {
        	    localizedName: Duo Factory
        		consumes: {
        			remove: all
        			item: copper
        		}
        		uiIcon: block-duo-ui
        		region: block-duo-full
        		outputItems: [fissile-matter/1]
        		drawer: [
        			{
        				type: DrawRegion
        				name: block-1
        			}
        			{
        				type: DrawRegion
        				rotateSpeed: 1
        				name: duo-preview
        			}
        		]
        	}
        }
        unit: {
        	dagger: {
        		region: duo-preview
        		weapons: [
        			{
        			    x: 0
        			    y: 0
        			    reload: 20
        				shoot: {
        					type: ShootAlternate
        					spread: 3.5
        				}
        				bullet: {
        					width: 7
        					height: 9
        					lifetime: 60
        					frontColor: eac1a8
        					backColor: d39169
        				}
        			}
        		]
        	}
        }
        "#]);

    assert_no_warnings();
    reset();
    assert_eq!("large-weapon", *dagger().weapons.borrow()[0].name.borrow());
    assert!(Blocks::pulverizer().has_power.get(), "the consumers of the pulverizer must be restored");
}

/// Not in the Java tests: fields of nested value objects, controllers, commands, and the undo of a patch that is replaced by another.
fn port_extras() {
    apply(&["block.duo.requirements.0.amount: 7\nunit.dagger.defaultCommand: rebuild\nblock.duo.ammoTypes.copper.damage: 55"]);
    assert_no_warnings();
    let duo = class::<ItemTurret>(Blocks::duo());
    let copper = || duo.ammo_types.borrow().iter().find(|(i, _)| same(*i, Items::copper())).map(|(_, b)| b.damage.get()).unwrap();
    assert_eq!(7, Blocks::duo().requirements.borrow()[0].amount);
    assert_eq!(55.0, copper());
    assert!(dagger().default_command.get().is_some_and(|c| std::ptr::eq(c, UnitCommand::rebuild_command())));

    apply(&["block.duo.health: 12"]);
    assert_eq!(12, Blocks::duo().health.get());
    assert_ne!(7, Blocks::duo().requirements.borrow()[0].amount);
    assert_ne!(55.0, copper());

    reset();
    assert_ne!(12, Blocks::duo().health.get());
}

#[test]
fn patcher_tests() {
    launch_application(false);

    let tests: &[(&str, fn())] = &[
        ("unitFactoryPlans", unit_factory_plans),
        ("reconstructorPlans", reconstructor_plans),
        ("reconstructorPlansEditSpecific", reconstructor_plans_edit_specific),
        ("reconstructorPlansAdd", reconstructor_plans_add),
        ("consumeApply", consume_apply),
        ("unitWeapons", unit_weapons),
        ("uUnitWeaponReassign", unit_weapon_reassign),
        ("unitAbilities", unit_abilities),
        ("unitAbilitiesArray", unit_abilities_array),
        ("unitTypeObject", unit_type_object),
        ("unitFlagsArray", unit_flags_array),
        ("unitFlags", unit_flags),
        ("unitType", unit_type),
        ("cannotPatch", cannot_patch),
        ("assignStringToObject", assign_string_to_object),
        ("gibberish", gibberish),
        ("noIdAssign", no_id_assign),
        ("unknownFieldWarn", unknown_field_warn),
        ("objectFloatMap", object_float_map),
        ("specificArrayRequirements", specific_array_requirements),
        ("attributes", attributes),
        ("singleValue", single_value),
        ("noResolution", no_resolution),
        ("setMultiAdd", set_multi_add),
        ("ammoReassign", ammo_reassign),
        ("indexAccess", index_access),
        ("nestedArrays", nested_arrays),
        ("arrayMulti", array_multi),
        ("customAttribute", custom_attribute),
        ("addWeapon", add_weapon),
        ("bigPatch", big_patch),
        ("portExtras", port_extras),
    ];
    let mut failed = Vec::new();
    for (name, test) in tests {
        // `resetBefore`
        reset();
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(test)).is_err() {
            eprintln!("FAILED {name}");
            failed.push(*name);
        }
    }
    reset();
    assert!(failed.is_empty(), "failed: {failed:?}");
}

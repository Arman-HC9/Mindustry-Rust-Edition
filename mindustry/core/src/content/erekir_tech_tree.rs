// port of: Mindustry-160.8/core/src/mindustry/content/ErekirTechTree.java

// Generated from the Java DSL by tools/techtree2rs.py (the tree is data: edit the Java, not this file); `rebalance` and the
// head of `load` are hand-written.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::object_float_map::ObjectFloatMap;
use arc_core::struct_::seq::Seq;

use crate::content::blocks::Blocks;
use crate::content::items::Items;
use crate::content::liquids::Liquids;
use crate::content::planets::Planets;
use crate::content::sector_presets::SectorPresets;
use crate::content::tech_tree::TechTree;
use crate::content::unit_types::UnitTypes;
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::game::objectives::{Objective, OnPlanet, OnSector, Research, SectorComplete};
use crate::type_::item::Item;
use crate::type_::unit::erekir_unit_type::ErekirUnitType;
use crate::vars::Vars;
use crate::world::blocks::defense::turrets::continuous_liquid_turret::ContinuousLiquidTurret;
use crate::world::blocks::defense::turrets::continuous_turret::ContinuousTurret;
use crate::world::blocks::defense::turrets::item_turret::ItemTurret;
use crate::world::blocks::defense::turrets::turret::Turret;

thread_local! {
    static BALANCED: RefCell<IntSet> = RefCell::new(IntSet::new());
}

pub struct ErekirTechTree;

impl ErekirTechTree {
    fn rebalance_bullet(bullet: &dyn BulletTypeT) {
        if BALANCED.with(|b| b.borrow_mut().add(bullet.bullet_type().id.get() as i32)) {
            bullet.bullet_type().damage.set(bullet.bullet_type().damage.get() * 0.75);
        }
    }

    // TODO remove this
    pub fn rebalance() {
        for unit in Vars::content().units() {
            if (unit as &dyn crate::ctype::content::ContentT).find_class::<ErekirUnitType>().is_some() {
                for weapon in unit.unit_type().weapons.borrow().iter() {
                    Self::rebalance_bullet(weapon.weapon().bullet.get().expect("NullPointerException: bullet"));
                }
            }
        }

        for block in Vars::content().blocks() {
            let c: &'static dyn crate::ctype::content::ContentT = block;
            if c.find_class::<Turret>().is_some()
                && block.block().requirements.borrow().iter().any(|i| !Items::serpulo_items().iter().any(|s| std::ptr::eq(*s, i.item)))
            {
                if let Some(item) = c.find_class::<ItemTurret>() {
                    for (_, bullet) in item.ammo_types.borrow().iter() {
                        Self::rebalance_bullet(*bullet);
                    }
                } else if let Some(cont) = c.find_class::<ContinuousLiquidTurret>() {
                    for (_, bullet) in cont.ammo_types.borrow().iter() {
                        Self::rebalance_bullet(*bullet);
                    }
                } else if let Some(cont) = c.find_class::<ContinuousTurret>() {
                    Self::rebalance_bullet(cont.shoot_type.get().unwrap());
                }
            }
        }
    }

    pub fn load() {
        Self::rebalance();

        // TODO might be unnecessary with no asteroids
        let erekir_sector: Seq<Rc<dyn Objective>> = Seq::with(vec![Rc::new(OnPlanet::new(Planets::erekir())) as Rc<dyn Objective>]);

        let mut cost_multipliers: ObjectFloatMap<&'static Item> = ObjectFloatMap::new();
        for item in Vars::content().items() {
            cost_multipliers.put(item, 0.9);
        }

        // these are hard to make
        cost_multipliers.put(Items::oxide(), 0.5);
        cost_multipliers.put(Items::surge_alloy(), 0.7);
        cost_multipliers.put(Items::carbide(), 0.3);
        cost_multipliers.put(Items::phase_fabric(), 0.2);
        let cost_multipliers = Rc::new(RefCell::new(cost_multipliers));

        Planets::erekir().tech_tree.set(Some(TechTree::node_root_unlock("erekir", Blocks::core_bastion(), true, || {
            *TechTree::context().unwrap().research_cost_multipliers.borrow_mut() = cost_multipliers.clone();

            TechTree::node_obj(Blocks::duct(), erekir_sector.clone(), || {
                TechTree::node(Blocks::duct_router(), || {
                    TechTree::node(Blocks::duct_bridge(), || {
                        TechTree::node(Blocks::armored_duct(), || {
                            TechTree::node(Blocks::surge_conveyor(), || {
                                TechTree::node_leaf(Blocks::surge_router());
                            });
                        });
                        TechTree::node(Blocks::unit_cargo_loader(), || {
                            TechTree::node(Blocks::unit_cargo_unload_point(), || {
                            });
                        });
                    });
                    TechTree::node_obj(Blocks::overflow_duct(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                        TechTree::node_leaf(Blocks::underflow_duct());
                        TechTree::node(Blocks::reinforced_container(), || {
                            TechTree::node(Blocks::duct_unloader(), || {
                            });
                            TechTree::node(Blocks::reinforced_vault(), || {
                            });
                        });
                    });
                    TechTree::node_obj(Blocks::reinforced_message(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                        TechTree::node(Blocks::canvas(), || {
                            TechTree::node_leaf(Blocks::large_canvas());
                        });
                    });
                });
                TechTree::node_obj(Blocks::reinforced_payload_conveyor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::atlas())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(Blocks::payload_mass_driver(), Seq::with(vec![Rc::new(Research::new(Blocks::silicon_arc_furnace())) as Rc<dyn Objective>, Rc::new(OnSector::new(SectorPresets::split())) as Rc<dyn Objective>]), || {
                        TechTree::node(Blocks::payload_loader(), || {
                            TechTree::node(Blocks::payload_unloader(), || {
                                TechTree::node(Blocks::large_payload_mass_driver(), || {
                                });
                            });
                        });
                        TechTree::node_obj(Blocks::constructor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::split())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::small_deconstructor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::peaks())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(Blocks::large_constructor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                                });
                                TechTree::node_obj(Blocks::deconstructor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                                });
                            });
                        });
                    });
                    TechTree::node(Blocks::reinforced_payload_router(), || {
                    });
                });
            });
            TechTree::node(Blocks::plasma_bore(), || {
                TechTree::node_obj(Blocks::impact_drill(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(Blocks::large_plasma_bore(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::caldera())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::eruption_drill(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                        });
                        TechTree::node_obj(Blocks::large_cliff_crusher(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                        });
                    });
                });
            });
            TechTree::node(Blocks::turbine_condenser(), || {
                TechTree::node(Blocks::beam_node(), || {
                    TechTree::node_obj(Blocks::vent_condenser(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::chemical_combustion_chamber(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::basin())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::pyrolysis_generator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crevice())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(Blocks::flux_reactor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crossroads())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::cyanogen_synthesizer())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(Blocks::neoplasia_reactor(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                    });
                                });
                            });
                        });
                    });
                    TechTree::node_obj(Blocks::beam_tower(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::peaks())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::beam_link(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crossroads())) as Rc<dyn Objective>]), || {
                        });
                    });
                    TechTree::node_obj(Blocks::regen_projector(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::peaks())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::build_tower(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::shockwave_tower(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                            });
                        });
                    });
                });
                TechTree::node_obj(Blocks::reinforced_conduit(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(Blocks::reinforced_pump(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::basin())) as Rc<dyn Objective>]), || {
                    });
                    TechTree::node(Blocks::reinforced_liquid_junction(), || {
                        TechTree::node(Blocks::reinforced_bridge_conduit(), || {
                        });
                        TechTree::node(Blocks::reinforced_liquid_router(), || {
                            TechTree::node(Blocks::reinforced_liquid_container(), || {
                                TechTree::node_obj(Blocks::reinforced_liquid_tank(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::intersect())) as Rc<dyn Objective>]), || {
                                });
                            });
                        });
                    });
                });
                TechTree::node(Blocks::cliff_crusher(), || {
                    TechTree::node(Blocks::silicon_arc_furnace(), || {
                        TechTree::node_obj(Blocks::electrolyzer(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::atlas())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::oxidation_chamber(), Seq::with(vec![Rc::new(Research::new(Blocks::tank_refabricator())) as Rc<dyn Objective>, Rc::new(OnSector::new(SectorPresets::marsh())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(Blocks::surge_crucible(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::ravine())) as Rc<dyn Objective>]), || {
                                });
                                TechTree::node_obj(Blocks::heat_redirector(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::ravine())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(Blocks::electric_heater(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::ravine())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::afflict())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(Blocks::slag_heater(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::caldera())) as Rc<dyn Objective>]), || {
                                        });
                                        TechTree::node_obj(Blocks::atmospheric_concentrator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::caldera())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(Blocks::cyanogen_synthesizer(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                                            });
                                        });
                                        TechTree::node_obj(Blocks::carbide_crucible(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crevice())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(Blocks::phase_synthesizer(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                                TechTree::node_obj(Blocks::phase_heater(), Seq::with(vec![Rc::new(Research::new(Blocks::phase_synthesizer())) as Rc<dyn Objective>]), || {
                                                });
                                            });
                                        });
                                        TechTree::node(Blocks::heat_router(), || {
                                            TechTree::node(Blocks::small_heat_redirector(), || {
                                            });
                                        });
                                    });
                                });
                            });
                            TechTree::node_obj(Blocks::slag_incinerator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::basin())) as Rc<dyn Objective>]), || {
                            });
                        });
                    });
                });
            });
            TechTree::node_obj(Blocks::breach(), Seq::with(vec![Rc::new(Research::new(Blocks::silicon_arc_furnace())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::tank_fabricator())) as Rc<dyn Objective>]), || {
                TechTree::node(Blocks::beryllium_wall(), || {
                    TechTree::node(Blocks::beryllium_wall_large(), || {
                    });
                    TechTree::node(Blocks::tungsten_wall(), || {
                        TechTree::node(Blocks::tungsten_wall_large(), || {
                            TechTree::node(Blocks::blast_door(), || {
                            });
                        });
                        TechTree::node(Blocks::reinforced_surge_wall(), || {
                            TechTree::node(Blocks::reinforced_surge_wall_large(), || {
                                TechTree::node(Blocks::shielded_wall(), || {
                                });
                            });
                        });
                        TechTree::node(Blocks::carbide_wall(), || {
                            TechTree::node(Blocks::carbide_wall_large(), || {
                            });
                        });
                    });
                });
                TechTree::node_obj(Blocks::diffuse(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::lake())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(Blocks::sublimate(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::marsh())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::afflict(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::ravine())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::titan(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(Blocks::lustre(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crevice())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(Blocks::smite(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                    });
                                });
                            });
                        });
                    });
                    TechTree::node_obj(Blocks::disperse(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::scathe(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::malign(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                            });
                        });
                    });
                });
                TechTree::node_obj(Blocks::radar(), Seq::with(vec![Rc::new(Research::new(Blocks::beam_node())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::turbine_condenser())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::tank_fabricator())) as Rc<dyn Objective>, Rc::new(OnSector::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                });
            });
            TechTree::node_obj(Blocks::core_citadel(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::peaks())) as Rc<dyn Objective>]), || {
                TechTree::node_obj(Blocks::core_acropolis(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                });
            });
            TechTree::node_obj(Blocks::tank_fabricator(), Seq::with(vec![Rc::new(Research::new(Blocks::silicon_arc_furnace())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::plasma_bore())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::turbine_condenser())) as Rc<dyn Objective>]), || {
                TechTree::node_leaf(UnitTypes::stell());
                TechTree::node_obj(Blocks::unit_repair_tower(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::ravine())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::mech_refabricator())) as Rc<dyn Objective>]), || {
                });
                TechTree::node_obj(Blocks::ship_fabricator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::lake())) as Rc<dyn Objective>]), || {
                    TechTree::node_leaf(UnitTypes::elude());
                    TechTree::node_obj(Blocks::mech_fabricator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::intersect())) as Rc<dyn Objective>]), || {
                        TechTree::node_leaf(UnitTypes::merui());
                        TechTree::node_obj(Blocks::tank_refabricator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::atlas())) as Rc<dyn Objective>]), || {
                            TechTree::node_leaf(UnitTypes::locus());
                            TechTree::node_obj(Blocks::mech_refabricator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::basin())) as Rc<dyn Objective>]), || {
                                TechTree::node_leaf(UnitTypes::cleroi());
                                TechTree::node_obj(Blocks::ship_refabricator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::peaks())) as Rc<dyn Objective>]), || {
                                    TechTree::node_leaf(UnitTypes::avert());
                                    TechTree::node_obj(Blocks::prime_refabricator(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                                        TechTree::node_leaf(UnitTypes::precept());
                                        TechTree::node_leaf(UnitTypes::anthicus());
                                        TechTree::node_leaf(UnitTypes::obviate());
                                    });
                                    TechTree::node_obj(Blocks::tank_assembler(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::siege())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::constructor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::atmospheric_concentrator())) as Rc<dyn Objective>]), || {
                                        TechTree::node(UnitTypes::vanquish(), || {
                                            TechTree::node_obj(UnitTypes::conquer(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                            });
                                        });
                                        TechTree::node_obj(Blocks::ship_assembler(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crossroads())) as Rc<dyn Objective>]), || {
                                            TechTree::node(UnitTypes::quell(), || {
                                                TechTree::node_obj(UnitTypes::disrupt(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                                });
                                            });
                                        });
                                        TechTree::node_obj(Blocks::mech_assembler(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::crossroads())) as Rc<dyn Objective>]), || {
                                            TechTree::node(UnitTypes::tecta(), || {
                                                TechTree::node_obj(UnitTypes::collaris(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                                });
                                            });
                                        });
                                        TechTree::node_obj(Blocks::basic_assembler_module(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::karst())) as Rc<dyn Objective>]), || {
                                        });
                                    });
                                });
                            });
                        });
                    });
                });
            });
            TechTree::node(SectorPresets::onset(), || {
                TechTree::node_obj(SectorPresets::aegis(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::onset())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::duct_router())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::duct_bridge())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(SectorPresets::lake(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::aegis())) as Rc<dyn Objective>]), || {
                    });
                    TechTree::node_obj(SectorPresets::intersect(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::aegis())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::lake())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::vent_condenser())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::ship_fabricator())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(SectorPresets::atlas(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::intersect())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::mech_fabricator())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(SectorPresets::split(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::atlas())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::reinforced_payload_conveyor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::reinforced_container())) as Rc<dyn Objective>]), || {
                            });
                            TechTree::node_obj(SectorPresets::basin(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::atlas())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(SectorPresets::marsh(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::basin())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(SectorPresets::ravine(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::marsh())) as Rc<dyn Objective>, Rc::new(Research::new(Liquids::slag())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(SectorPresets::caldera(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::peaks())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::ravine())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::heat_redirector())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(SectorPresets::stronghold(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::caldera())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::core_citadel())) as Rc<dyn Objective>]), || {
                                                TechTree::node_obj(SectorPresets::crevice(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::stronghold())) as Rc<dyn Objective>]), || {
                                                    TechTree::node_obj(SectorPresets::siege(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::crevice())) as Rc<dyn Objective>]), || {
                                                        TechTree::node_obj(SectorPresets::crossroads(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::siege())) as Rc<dyn Objective>]), || {
                                                            TechTree::node_obj(SectorPresets::karst(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::crossroads())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::core_acropolis())) as Rc<dyn Objective>]), || {
                                                                TechTree::node_obj(SectorPresets::origin(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::karst())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::core_acropolis())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::vanquish())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::disrupt())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::collaris())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::malign())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::basic_assembler_module())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::neoplasia_reactor())) as Rc<dyn Objective>]), || {
                                                                });
                                                            });
                                                        });
                                                    });
                                                });
                                            });
                                        });
                                    });
                                    TechTree::node_obj(SectorPresets::peaks(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::marsh())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::split())) as Rc<dyn Objective>]), || {
                                    });
                                });
                            });
                        });
                    });
                });
            });
            TechTree::node_produce(Items::beryllium(), || {
                TechTree::node_produce(Items::sand(), || {
                    TechTree::node_produce(Items::silicon(), || {
                        TechTree::node_produce(Items::oxide(), || {
                        });
                    });
                });
                TechTree::node_produce(Liquids::water(), || {
                    TechTree::node_produce(Liquids::ozone(), || {
                        TechTree::node_produce(Liquids::hydrogen(), || {
                            TechTree::node_produce(Liquids::nitrogen(), || {
                            });
                            TechTree::node_produce(Liquids::cyanogen(), || {
                                TechTree::node_produce(Liquids::neoplasm(), || {
                                });
                            });
                        });
                    });
                });
                TechTree::node_produce(Items::graphite(), || {
                    TechTree::node_produce(Items::tungsten(), || {
                        TechTree::node_produce(Liquids::slag(), || {
                        });
                        TechTree::node_produce(Liquids::arkycite(), || {
                        });
                        TechTree::node_produce(Items::thorium(), || {
                            TechTree::node_produce(Items::carbide(), || {
                            });
                        });
                        TechTree::node_produce(Items::surge_alloy(), || {
                            TechTree::node_produce(Items::phase_fabric(), || {
                            });
                        });
                    });
                });
            });
        })));
    }
}

// port of: Mindustry-160.8/core/src/mindustry/content/SerpuloTechTree.java

// Generated from the Java DSL by tools/techtree2rs.py (the tree is data: edit the Java, not this file).

use std::rc::Rc;

use arc_core::struct_::seq::Seq;

use crate::content::blocks::Blocks;
use crate::content::planets::Planets;
use crate::content::sector_presets::SectorPresets;
use crate::content::tech_tree::TechTree;
use crate::content::unit_types::UnitTypes;
use crate::content::items::Items;
use crate::content::liquids::Liquids;
use crate::game::objectives::{Objective, OnSector, Research, SectorComplete};
use crate::type_::item_stack::ItemStack;

pub struct SerpuloTechTree;

impl SerpuloTechTree {
    pub fn load() {
        Planets::serpulo().tech_tree.set(Some(TechTree::node_root("serpulo", Blocks::core_shard(), || {
            TechTree::node(Blocks::conveyor(), || {
                TechTree::node(Blocks::junction(), || {
                    TechTree::node(Blocks::router(), || {
                        TechTree::node_obj(Blocks::advanced_launch_pad(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::extraction_outpost())) as Rc<dyn Objective>]), || {
                            TechTree::node(Blocks::landing_pad(), || {
                                TechTree::node_obj(Blocks::interplanetary_accelerator(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::planetary_terminal())) as Rc<dyn Objective>]), || {
                                });
                            });
                        });
                        TechTree::node_leaf(Blocks::distributor());
                        TechTree::node(Blocks::sorter(), || {
                            TechTree::node_leaf(Blocks::inverted_sorter());
                            TechTree::node(Blocks::overflow_gate(), || {
                                TechTree::node_leaf(Blocks::underflow_gate());
                            });
                        });
                        TechTree::node_obj(Blocks::container(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::biomass_facility())) as Rc<dyn Objective>]), || {
                            TechTree::node_leaf(Blocks::unloader());
                            TechTree::node_obj(Blocks::vault(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::stained_mountains())) as Rc<dyn Objective>]), || {
                            });
                        });
                        TechTree::node(Blocks::item_bridge(), || {
                            TechTree::node_obj(Blocks::titanium_conveyor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(Blocks::mass_driver(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::tar_fields())) as Rc<dyn Objective>]), || {
                                    TechTree::node(Blocks::phase_conveyor(), || {
                                    });
                                });
                                TechTree::node(Blocks::payload_conveyor(), || {
                                    TechTree::node(Blocks::payload_router(), || {
                                    });
                                });
                                TechTree::node(Blocks::plastanium_conveyor(), || {
                                    TechTree::node(Blocks::armored_conveyor(), || {
                                    });
                                });
                            });
                        });
                    });
                });
            });
            TechTree::node(Blocks::core_foundation(), || {
                TechTree::node(Blocks::core_nucleus(), || {
                });
            });
            TechTree::node(Blocks::mechanical_drill(), || {
                TechTree::node(Blocks::mechanical_pump(), || {
                    TechTree::node(Blocks::conduit(), || {
                        TechTree::node(Blocks::liquid_junction(), || {
                            TechTree::node(Blocks::liquid_router(), || {
                                TechTree::node(Blocks::liquid_container(), || {
                                    TechTree::node_leaf(Blocks::liquid_tank());
                                });
                                TechTree::node_leaf(Blocks::bridge_conduit());
                                TechTree::node_obj(Blocks::pulse_conduit(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>]), || {
                                    TechTree::node(Blocks::phase_conduit(), || {
                                    });
                                    TechTree::node(Blocks::plated_conduit(), || {
                                    });
                                    TechTree::node(Blocks::rotary_pump(), || {
                                        TechTree::node(Blocks::impulse_pump(), || {
                                        });
                                    });
                                });
                            });
                        });
                    });
                });
                TechTree::node(Blocks::graphite_press(), || {
                    TechTree::node_obj(Blocks::pneumatic_drill(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::frozen_forest())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::cultivator(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::biomass_facility())) as Rc<dyn Objective>]), || {
                        });
                        TechTree::node(Blocks::laser_drill(), || {
                            TechTree::node_obj(Blocks::blast_drill(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::nuclear_complex())) as Rc<dyn Objective>]), || {
                            });
                            TechTree::node_obj(Blocks::water_extractor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::salt_flats())) as Rc<dyn Objective>]), || {
                                TechTree::node(Blocks::oil_extractor(), || {
                                });
                            });
                        });
                    });
                    TechTree::node_obj(Blocks::pyratite_mixer(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::blast_mixer(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::facility32m())) as Rc<dyn Objective>]), || {
                        });
                    });
                    TechTree::node_obj(Blocks::silicon_smelter(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::frozen_forest())) as Rc<dyn Objective>]), || {
                        TechTree::node(Blocks::spore_press(), || {
                            TechTree::node(Blocks::coal_centrifuge(), || {
                                TechTree::node(Blocks::multi_press(), || {
                                    TechTree::node(Blocks::silicon_crucible(), || {
                                    });
                                });
                            });
                            TechTree::node_obj(Blocks::plastanium_compressor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(Blocks::phase_weaver(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::impact0078())) as Rc<dyn Objective>]), || {
                                });
                            });
                        });
                        TechTree::node_obj(Blocks::kiln(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>]), || {
                            TechTree::node(Blocks::pulverizer(), || {
                                TechTree::node(Blocks::incinerator(), || {
                                    TechTree::node(Blocks::melter(), || {
                                        TechTree::node_obj(Blocks::surge_smelter(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::coastline())) as Rc<dyn Objective>]), || {
                                        });
                                        TechTree::node(Blocks::separator(), || {
                                            TechTree::node(Blocks::disassembler(), || {
                                            });
                                        });
                                        TechTree::node(Blocks::cryofluid_mixer(), || {
                                        });
                                    });
                                });
                            });
                        });
                        TechTree::node(Blocks::micro_processor(), || {
                            TechTree::node(Blocks::switch_block(), || {
                                TechTree::node(Blocks::message(), || {
                                    TechTree::node(Blocks::logic_display(), || {
                                        TechTree::node(Blocks::large_logic_display(), || {
                                        });
                                        TechTree::node(Blocks::tile_logic_display(), || {
                                        });
                                    });
                                    TechTree::node(Blocks::memory_cell(), || {
                                        TechTree::node(Blocks::memory_bank(), || {
                                        });
                                    });
                                });
                                TechTree::node(Blocks::logic_processor(), || {
                                    TechTree::node(Blocks::hyper_processor(), || {
                                    });
                                });
                            });
                        });
                        TechTree::node(Blocks::illuminator(), || {
                        });
                    });
                });
                TechTree::node_obj(Blocks::combustion_generator(), Seq::with(vec![Rc::new(Research::new(Items::coal())) as Rc<dyn Objective>]), || {
                    TechTree::node(Blocks::power_node(), || {
                        TechTree::node(Blocks::power_node_large(), || {
                            TechTree::node(Blocks::diode(), || {
                                TechTree::node(Blocks::surge_tower(), || {
                                });
                            });
                        });
                        TechTree::node(Blocks::battery(), || {
                            TechTree::node(Blocks::battery_large(), || {
                            });
                        });
                        TechTree::node(Blocks::mender(), || {
                            TechTree::node(Blocks::mend_projector(), || {
                                TechTree::node_obj(Blocks::force_projector(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::impact0078())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(Blocks::overdrive_projector(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::impact0078())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(Blocks::overdrive_dome(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::desolate_rift())) as Rc<dyn Objective>]), || {
                                        });
                                    });
                                });
                                TechTree::node(Blocks::repair_point(), || {
                                    TechTree::node(Blocks::repair_turret(), || {
                                    });
                                });
                            });
                        });
                        TechTree::node_obj(Blocks::steam_generator(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>]), || {
                            TechTree::node(Blocks::thermal_generator(), || {
                                TechTree::node(Blocks::differential_generator(), || {
                                    TechTree::node_obj(Blocks::thorium_reactor(), Seq::with(vec![Rc::new(Research::new(Liquids::cryofluid())) as Rc<dyn Objective>, Rc::new(OnSector::new(SectorPresets::nuclear_complex())) as Rc<dyn Objective>]), || {
                                        TechTree::node(Blocks::impact_reactor(), || {
                                        });
                                        TechTree::node(Blocks::rtg_generator(), || {
                                        });
                                    });
                                });
                            });
                        });
                        TechTree::node(Blocks::solar_panel(), || {
                            TechTree::node(Blocks::large_solar_panel(), || {
                            });
                        });
                    });
                });
            });
            TechTree::node(Blocks::duo(), || {
                TechTree::node(Blocks::copper_wall(), || {
                    TechTree::node(Blocks::copper_wall_large(), || {
                        TechTree::node(Blocks::scrap_wall(), || {
                            TechTree::node(Blocks::scrap_wall_large(), || {
                                TechTree::node(Blocks::scrap_wall_huge(), || {
                                    TechTree::node_leaf(Blocks::scrap_wall_gigantic());
                                });
                            });
                        });
                        TechTree::node(Blocks::titanium_wall(), || {
                            TechTree::node_leaf(Blocks::titanium_wall_large());
                            TechTree::node(Blocks::door(), || {
                                TechTree::node_leaf(Blocks::door_large());
                            });
                            TechTree::node(Blocks::plastanium_wall(), || {
                                TechTree::node(Blocks::plastanium_wall_large(), || {
                                });
                            });
                            TechTree::node(Blocks::thorium_wall(), || {
                                TechTree::node_leaf(Blocks::thorium_wall_large());
                                TechTree::node(Blocks::surge_wall(), || {
                                    TechTree::node_leaf(Blocks::surge_wall_large());
                                    TechTree::node(Blocks::phase_wall(), || {
                                        TechTree::node_leaf(Blocks::phase_wall_large());
                                    });
                                });
                            });
                        });
                    });
                });
                TechTree::node(Blocks::scatter(), || {
                    TechTree::node_obj(Blocks::hail(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>]), || {
                        TechTree::node(Blocks::salvo(), || {
                            TechTree::node(Blocks::swarmer(), || {
                                TechTree::node(Blocks::cyclone(), || {
                                    TechTree::node_obj(Blocks::spectre(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::nuclear_complex())) as Rc<dyn Objective>]), || {
                                    });
                                });
                            });
                            TechTree::node(Blocks::ripple(), || {
                                TechTree::node(Blocks::fuse(), || {
                                });
                            });
                        });
                    });
                });
                TechTree::node_obj(Blocks::arc(), Seq::with(vec![Rc::new(OnSector::new(SectorPresets::frozen_forest())) as Rc<dyn Objective>]), || {
                    TechTree::node(Blocks::scorch(), || {
                        TechTree::node(Blocks::wave(), || {
                            TechTree::node(Blocks::parallax(), || {
                                TechTree::node(Blocks::segment(), || {
                                });
                            });
                            TechTree::node_obj(Blocks::tsunami(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::naval_fortress())) as Rc<dyn Objective>]), || {
                            });
                        });
                        TechTree::node(Blocks::lancer(), || {
                            TechTree::node(Blocks::meltdown(), || {
                                TechTree::node(Blocks::foreshadow(), || {
                                });
                            });
                            TechTree::node(Blocks::shock_mine(), || {
                            });
                        });
                    });
                });
            });
            TechTree::node(Blocks::ground_factory(), || {
                TechTree::node(UnitTypes::dagger(), || {
                    TechTree::node(UnitTypes::mace(), || {
                        TechTree::node(UnitTypes::fortress(), || {
                            TechTree::node(UnitTypes::scepter(), || {
                                TechTree::node_obj(UnitTypes::reign(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::desolate_rift())) as Rc<dyn Objective>]), || {
                                });
                            });
                        });
                    });
                    TechTree::node_obj(UnitTypes::nova(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::fungal_pass())) as Rc<dyn Objective>]), || {
                        TechTree::node(UnitTypes::pulsar(), || {
                            TechTree::node(UnitTypes::quasar(), || {
                                TechTree::node(UnitTypes::vela(), || {
                                    TechTree::node(UnitTypes::corvus(), || {
                                    });
                                });
                            });
                        });
                    });
                    TechTree::node_req_obj(UnitTypes::crawler(), ItemStack::with(&[(Items::silicon(), 400), (Items::graphite(), 400)]), None, || {
                        TechTree::node(UnitTypes::atrax(), || {
                            TechTree::node(UnitTypes::spiroct(), || {
                                TechTree::node(UnitTypes::arkyid(), || {
                                    TechTree::node_obj(UnitTypes::toxopid(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::mycelial_bastion())) as Rc<dyn Objective>]), || {
                                    });
                                });
                            });
                        });
                    });
                });
                TechTree::node(Blocks::air_factory(), || {
                    TechTree::node(UnitTypes::flare(), || {
                        TechTree::node(UnitTypes::horizon(), || {
                            TechTree::node(UnitTypes::zenith(), || {
                                TechTree::node(UnitTypes::antumbra(), || {
                                    TechTree::node(UnitTypes::eclipse(), || {
                                    });
                                });
                            });
                        });
                        TechTree::node(UnitTypes::mono(), || {
                            TechTree::node(UnitTypes::poly(), || {
                                TechTree::node(UnitTypes::mega(), || {
                                    TechTree::node(UnitTypes::quad(), || {
                                        TechTree::node(UnitTypes::oct(), || {
                                        });
                                    });
                                });
                            });
                        });
                    });
                    TechTree::node_obj(Blocks::naval_factory(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::ruinous_shores())) as Rc<dyn Objective>]), || {
                        TechTree::node(UnitTypes::risso(), || {
                            TechTree::node(UnitTypes::minke(), || {
                                TechTree::node(UnitTypes::bryde(), || {
                                    TechTree::node(UnitTypes::sei(), || {
                                        TechTree::node_obj(UnitTypes::omura(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::littoral_shipyard())) as Rc<dyn Objective>]), || {
                                        });
                                    });
                                });
                            });
                            TechTree::node_obj(UnitTypes::retusa(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(UnitTypes::oxynoe(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::coastline())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(UnitTypes::cyerce(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::perilous_harbor())) as Rc<dyn Objective>]), || {
                                        TechTree::node(UnitTypes::aegires(), || {
                                            TechTree::node_obj(UnitTypes::navanax(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::naval_fortress())) as Rc<dyn Objective>]), || {
                                            });
                                        });
                                    });
                                });
                            });
                        });
                    });
                });
                TechTree::node_obj(Blocks::additive_reconstructor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::fungal_pass())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(Blocks::multiplicative_reconstructor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::frontier())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(Blocks::exponential_reconstructor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::overgrowth())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(Blocks::tetrative_reconstructor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::mycelial_bastion())) as Rc<dyn Objective>]), || {
                            });
                        });
                    });
                });
            });
            TechTree::node(SectorPresets::ground_zero(), || {
                TechTree::node_obj(SectorPresets::frozen_forest(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::ground_zero())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::junction())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::router())) as Rc<dyn Objective>]), || {
                    TechTree::node_obj(SectorPresets::cratered_battleground(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::frozen_forest())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::mender())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::combustion_generator())) as Rc<dyn Objective>]), || {
                        TechTree::node_obj(SectorPresets::ruinous_shores(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::graphite_press())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::kiln())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::mechanical_pump())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(SectorPresets::windswept_islands(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::ruinous_shores())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::pneumatic_drill())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::hail())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::silicon_smelter())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::steam_generator())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(SectorPresets::salt_flats(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::fungal_pass())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::frontier())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::ground_factory())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::additive_reconstructor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::air_factory())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::door())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(SectorPresets::tar_fields(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::salt_flats())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::coal_centrifuge())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::conduit())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::wave())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(SectorPresets::impact0078(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::tar_fields())) as Rc<dyn Objective>, Rc::new(Research::new(Items::thorium())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::lancer())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::salvo())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::core_foundation())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(SectorPresets::desolate_rift(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::impact0078())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::thermal_generator())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::thorium_reactor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::core_nucleus())) as Rc<dyn Objective>]), || {
                                                TechTree::node_obj(SectorPresets::planetary_terminal(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::desolate_rift())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::nuclear_complex())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::extraction_outpost())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::mycelial_bastion())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::littoral_shipyard())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::omura())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::advanced_launch_pad())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::mass_driver())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::impact_reactor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::tetrative_reconstructor())) as Rc<dyn Objective>]), || {
                                                });
                                            });
                                        });
                                    });
                                    TechTree::node_obj(SectorPresets::coastline(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::tar_fields())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::salt_flats())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::naval_factory())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::payload_conveyor())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(SectorPresets::testing_grounds(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::coastline())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::cryofluid_mixer())) as Rc<dyn Objective>, Rc::new(Research::new(Liquids::cryofluid())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::water_extractor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::ripple())) as Rc<dyn Objective>]), || {
                                        });
                                        TechTree::node_obj(SectorPresets::naval_fortress(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::coastline())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::extraction_outpost())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::core_nucleus())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::mass_driver())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::oxynoe())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::minke())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::bryde())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::cyclone())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::ripple())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(SectorPresets::sunken_pier(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::naval_fortress())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::coastline())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::multiplicative_reconstructor())) as Rc<dyn Objective>]), || {
                                            });
                                            TechTree::node_obj(SectorPresets::weathered_channels(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::impact0078())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::naval_fortress())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::bryde())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::surge_smelter())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::overdrive_projector())) as Rc<dyn Objective>]), || {
                                            });
                                        });
                                    });
                                });
                            });
                        });
                        TechTree::node_obj(SectorPresets::biomass_facility(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::cratered_battleground())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::power_node())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::steam_generator())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::scatter())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::graphite_press())) as Rc<dyn Objective>]), || {
                            TechTree::node_obj(SectorPresets::stained_mountains(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::biomass_facility())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::pneumatic_drill())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::silicon_smelter())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(SectorPresets::facility32m(), Seq::with(vec![Rc::new(Research::new(Blocks::plastanium_compressor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::lancer())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::salvo())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::stained_mountains())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>]), || {
                                });
                                TechTree::node_obj(SectorPresets::infested_canyons(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::fungal_pass())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::frontier())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::naval_factory())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::risso())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::minke())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::additive_reconstructor())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(SectorPresets::nuclear_complex(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::infested_canyons())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::thermal_generator())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::laser_drill())) as Rc<dyn Objective>, Rc::new(Research::new(Items::plastanium())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::swarmer())) as Rc<dyn Objective>]), || {
                                    });
                                    TechTree::node_obj(SectorPresets::tainted_woods(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::infested_canyons())) as Rc<dyn Objective>, Rc::new(Research::new(Items::spore_pod())) as Rc<dyn Objective>, Rc::new(Research::new(Items::plastanium())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::wave())) as Rc<dyn Objective>]), || {
                                    });
                                });
                            });
                            TechTree::node_obj(SectorPresets::fungal_pass(), Seq::with(vec![Rc::new(Research::new(Blocks::ground_factory())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::dagger())) as Rc<dyn Objective>]), || {
                                TechTree::node_obj(SectorPresets::frontier(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::biomass_facility())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::fungal_pass())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::ground_factory())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::air_factory())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::additive_reconstructor())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::mace())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::mono())) as Rc<dyn Objective>]), || {
                                    TechTree::node_obj(SectorPresets::perilous_harbor(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::biomass_facility())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::frontier())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::naval_factory())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::risso())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::retusa())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::steam_generator())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::cultivator())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::coal_centrifuge())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(SectorPresets::extraction_outpost(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::perilous_harbor())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::facility32m())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::multiplicative_reconstructor())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::risso())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::minke())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::fortress())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(SectorPresets::atolls(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::extraction_outpost())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::poly())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::mega())) as Rc<dyn Objective>]), || {
                                            });
                                        });
                                    });
                                    TechTree::node_obj(SectorPresets::overgrowth(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::frontier())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::windswept_islands())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::multiplicative_reconstructor())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::fortress())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::ripple())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::salvo())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::cultivator())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::spore_press())) as Rc<dyn Objective>]), || {
                                        TechTree::node_obj(SectorPresets::mycelial_bastion(), Seq::with(vec![Rc::new(Research::new(UnitTypes::atrax())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::spiroct())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::arkyid())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::multiplicative_reconstructor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::exponential_reconstructor())) as Rc<dyn Objective>]), || {
                                            TechTree::node_obj(SectorPresets::littoral_shipyard(), Seq::with(vec![Rc::new(SectorComplete::new(SectorPresets::desolate_rift())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::naval_fortress())) as Rc<dyn Objective>, Rc::new(SectorComplete::new(SectorPresets::mycelial_bastion())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::risso())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::minke())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::bryde())) as Rc<dyn Objective>, Rc::new(Research::new(UnitTypes::sei())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::spectre())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::additive_reconstructor())) as Rc<dyn Objective>, Rc::new(Research::new(Blocks::exponential_reconstructor())) as Rc<dyn Objective>]), || {
                                            });
                                        });
                                    });
                                });
                            });
                        });
                    });
                });
            });
            TechTree::node_produce(Items::copper(), || {
                TechTree::node_produce(Liquids::water(), || {
                });
                TechTree::node_produce(Items::lead(), || {
                    TechTree::node_produce(Items::titanium(), || {
                        TechTree::node_produce(Liquids::cryofluid(), || {
                        });
                        TechTree::node_produce(Items::thorium(), || {
                            TechTree::node_produce(Items::surge_alloy(), || {
                            });
                            TechTree::node_produce(Items::phase_fabric(), || {
                            });
                        });
                    });
                    TechTree::node_produce(Items::metaglass(), || {
                    });
                });
                TechTree::node_produce(Items::sand(), || {
                    TechTree::node_produce(Items::scrap(), || {
                        TechTree::node_produce(Liquids::slag(), || {
                        });
                    });
                    TechTree::node_produce(Items::coal(), || {
                        TechTree::node_produce(Items::graphite(), || {
                            TechTree::node_produce(Items::silicon(), || {
                            });
                        });
                        TechTree::node_produce(Items::pyratite(), || {
                            TechTree::node_produce(Items::blast_compound(), || {
                            });
                        });
                        TechTree::node_produce(Items::spore_pod(), || {
                        });
                        TechTree::node_produce(Liquids::oil(), || {
                            TechTree::node_produce(Items::plastanium(), || {
                            });
                        });
                    });
                });
            });
        })));
    }
}

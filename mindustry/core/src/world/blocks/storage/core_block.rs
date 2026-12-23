// port of: Mindustry-160.8/core/src/mindustry/world/blocks/storage/CoreBlock.java

#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
use std::rc::Rc;
use crate::content::fx::Fx;
use crate::ctype::content::ContentT;
use crate::entities::comp::player_comp::PlayerComp;
use crate::gen_::{Groups, Tex};
use crate::ui::styles::Styles;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::events::Events;
use arc_core::math::geom::vec2::Vec2;
use arc_core::util::time::Time;
use crate::entities::units_class::Units;
use crate::game::event_type::{BlockBuildEndEvent, CoreChangeEvent, Trigger};
use crate::game::team::Team;
use crate::gen_::{Playerc, Teamc, Unitc};
use crate::io::type_io::TypeIO;
use crate::logic::l_access::LAccess;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::blocks::storage::storage_block::StorageBuild;
use crate::world::tile::Tile;
use crate::entities::damage::Damage;
use arc_core::core::Core;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::geom::vector::Vector;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::scl::Scl;
use crate::ctype::unlockable_content::UnlockableExt;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::storage::storage_block::StorageBlock;

/// `CoreBlock`
#[mindustry_attrs::loads]
pub struct CoreBlock {
    pub storage_block: StorageBlock,
    #[load("@-thruster1", fallback = "clear-effect")]
    pub thruster1: RefCell<TextureRegion>,
    #[load("@-thruster2", fallback = "clear-effect")]
    pub thruster2: RefCell<TextureRegion>,
    pub thruster_length: Cell<f32>,
    pub thruster_offset: Cell<f32>,
    pub is_first_tier: Cell<bool>,
    /// If false, players can't respawn at this core.
    pub allow_spawn: Cell<bool>,
    /// If true, this core type requires a core zone to upgrade.
    pub requires_core_zone: Cell<bool>,
    pub incinerate_non_buildable: Cell<bool>,
    pub land_duration: Cell<f32>,
    pub launch_sound_volume: Cell<f32>,
    pub land_sound_volume: Cell<f32>,
    pub land_music: RefCell<std::sync::Arc<arc_core::audio::music::Music>>,
    pub launch_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub land_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub launch_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub land_zoom_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub land_zoom_from: Cell<f32>,
    pub land_zoom_to: Cell<f32>,
    pub capture_invicibility: Cell<f32>,
    pub unit_type: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
}

impl std::ops::Deref for CoreBlock {
    type Target = StorageBlock;

    fn deref(&self) -> &StorageBlock {
        &self.storage_block
    }
}

crate::impl_content!(CoreBlock, storage_block, CoreBlock::VT, unlockable);
crate::impl_block!(CoreBlock, CoreBlock::BVT);

impl CoreBlock {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.storage.CoreBlock",
        init: Self::init_content,
        post_init: |this| {
            (StorageBlock::VT.post_init)(this);
            let c = this.find_class::<CoreBlock>().expect("CoreBlock");
            // sync shown planets with unit spawned
            if let Some(u) = c.unit_type.get() {
                let planets = c.shown_planets.borrow().clone();
                u.unlockable_part().shown_planets.borrow_mut().extend(planets);
            }
        },
        ..StorageBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
 build_type: Some(CoreBuild::create), can_break: Self::can_break, can_replace: Self::can_replace, can_place_on: Self::can_place_on, place_began: Self::place_began, before_place_began: Self::before_place_began, ..StorageBlock::BVT };

    /// The fields and the constructor body of `CoreBlock(String name)`.
    pub fn new_part(name: &str) -> CoreBlock {
        let this = CoreBlock {
            storage_block: StorageBlock::new_part(name),
            thruster1: RefCell::new(Default::default()),
            thruster2: RefCell::new(Default::default()),
            thruster_length: Cell::new(14.0/4.0),
            thruster_offset: Cell::new(0.0),
            is_first_tier: Cell::new(false),
            allow_spawn: Cell::new(true),
            requires_core_zone: Cell::new(false),
            incinerate_non_buildable: Cell::new(false),
            land_duration: Cell::new(160.0),
            launch_sound_volume: Cell::new(1.0),
            land_sound_volume: Cell::new(1.0),
            land_music: RefCell::new(crate::gen_::Musics::land()),
            launch_sound: RefCell::new(crate::gen_::Sounds::coreLaunch()),
            land_sound: RefCell::new(crate::gen_::Sounds::coreLand()),
            launch_effect: Cell::new(crate::content::fx::Fx::launch().this()),
            land_zoom_interp: Cell::new(&arc_core::math::interp::pow3),
            land_zoom_from: Cell::new(0.02),
            land_zoom_to: Cell::new(4.0),
            capture_invicibility: Cell::new(60.0 * 15.0),
            unit_type: Cell::new(crate::content::unit_types::UnitTypes::alpha_opt()),
        };
        this.solid.set(true);
        this.update.set(true);
        this.has_items.set(true);
        this.always_allow_deposit.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::core);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::core]);
        this.unit_cap_modifier.set(10);
        this.sync.set(false);
        this.draw_disabled.set(false);
        this.can_overdrive.set(false);
        this.commandable.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.draw_cached.set(false);
        this.draw_dynamic.set(true);
        this.allowed_in_payloads.set(false);
        this.replaceable.set(false);
        *this.destroy_sound.borrow_mut() = crate::gen_::Sounds::explosionCore();
        this.destroy_sound_volume.set(1.6);
        this
    }

    /// `CoreBlock(String name)`
    pub fn new(name: &str) -> &'static CoreBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

thread_local! {
    /// `nextItems`: the items kept while a core is upgraded
    static NEXT_ITEMS: RefCell<Option<crate::world::modules::item_module::ItemModule>> = const { RefCell::new(None) };
}

impl CoreBlock {
    /// `playerSpawn(Tile tile, Player player)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "PlayerSpawnCallPacket")]
    pub fn player_spawn(tile: Option<Rc<Tile>>, player: Option<Rc<dyn Playerc>>) {
        let (Some(tile), Some(player)) = (tile, player) else { return };
        let Some(core) = tile.build() else { return };
        let Some(core_build) = core.find_class::<CoreBuild>() else { return };

        let spawn_type = core_build.core_block().unit_type.get().expect("NullPointerException: CoreBlock.unitType");
        if core.was_visible() {
            crate::content::fx::Fx::spawn().at(core.x(), core.y());
        }

        crate::gen_::Posc::set(&*player, core.x(), core.y());

        if !Vars::net().client() {
            let unit = spawn_type.create(tile.team());
            // reset reload so that the player can't shoot immediately
            for mount in unit.mounts().iter() {
                let mut mount = mount.borrow_mut();
                mount.reload = mount.weapon.reload.get();
            }
            unit.set(core.x(), core.y());
            unit.set_rotation(90.0);
            unit.impulse(0.0, 3.0);
            unit.set_spawned_by_core(true);
            let controller: Rc<dyn crate::entities::units::unit_controller::UnitController> = player.rc_playerc().expect("Playerc");
            unit.set_controller(controller);
            unit.add();
        }

        if Vars::state().is_campaign() && Vars::player_opt().is_some_and(|p| Rc::ptr_eq(&p, &player)) {
            crate::ctype::unlockable_content::UnlockableExt::unlock(spawn_type);
        }
    }

    pub const cloudScaling: f32 = 1700.0;
    pub const cfinScl: f32 = -2.0;
    pub const cfinOffset: f32 = 0.3;
    pub const calphaFinOffset: f32 = 0.25;
    pub const cloudAlpha: f32 = 0.81;
    pub const cloudAlphas: [f32; 6] = [0.0, 0.5, 1.0, 0.1, 0.0, 0.0];
    pub const thrusterSizes: [f32; 14] = [0.0, 0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0];

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<CoreBlock>().expect("ClassCastException: not a CoreBlock");
        this.light_radius.set(30.0 + 20.0 * this.size.get() as f32);
        this.fog_radius.set(std::cmp::max(this.fog_radius.get(), (this.light_radius.get() / 8.0 * 3.0) as i32 + 13));
        this.emit_light.set(true);
        crate::world::block::Block::init_block(c);
    }

    /// `canBreak(Tile tile)`
    pub fn can_break(_this: &dyn BlockT, tile: &Rc<Tile>) -> bool {
        let state = Vars::state();
        state.is_editor() || (state.rules.core_build_and_config && (tile.block() as &dyn ContentT).find_class::<CoreBlock>().is_some() && state.teams.cores(tile.team()).len() > 1)
    }

    /// `canReplace(Block other)`
    pub fn can_replace(this: &dyn BlockT, other: &dyn BlockT) -> bool {
        crate::world::block::Block::can_replace_base(this, other)
            || ((other as &dyn ContentT).find_class::<CoreBlock>().is_some() && this.size.get() >= other.size.get() && !std::ptr::addr_eq(other as *const dyn BlockT, this as *const dyn BlockT))
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on(this: &dyn BlockT, tile: &Rc<Tile>, team: &'static Team, _rotation: i32) -> bool {
        let state = Vars::state();
        if state.is_editor() || state.rules.core_build_and_config {
            return true;
        }

        let outer = (this as &dyn ContentT).find_class::<CoreBlock>().expect("CoreBlock");
        let core = team.core();

        let mut temp: arc_core::struct_::seq::Seq<Rc<Tile>> = arc_core::struct_::seq::Seq::new();
        tile.get_linked_tiles_as_seq(this, &mut temp);
        let any_bad = temp.iter().any(|o| !o.floor().allow_core_placement.get() || (o.block() as &dyn ContentT).find_class::<CoreBlock>().is_some());
        if !any_bad {
            return true;
        }

        let Some(core) = core else { return false };
        if !state.rules.infinite_resources && !core.items().as_ref().unwrap().has_stacks_mult(&outer.requirements.borrow(), state.rules.build_cost_multiplier) {
            return false;
        }

        (tile.block() as &dyn ContentT).find_class::<CoreBlock>().is_some()
            && this.size.get() > tile.block().size.get()
            && (!outer.requires_core_zone.get() || temp.iter().all(|o| o.floor().allow_core_placement.get()))
    }

    /// `placeBegan(Tile tile, Block previous, Unit builder)`
    pub fn place_began(this: &dyn BlockT, tile: &Rc<Tile>, previous: Option<&'static dyn BlockT>, builder: Option<&Rc<dyn Unitc>>) {
        if previous.is_some_and(|p| (p as &dyn ContentT).find_class::<CoreBlock>().is_some()) {
            tile.set_block_team(this.this(), tile.team());
            tile.block().place_effect.get().at_rot(tile.drawx(), tile.drawy(), tile.block().size.get() as f32);
            crate::content::fx::Fx::upgrade_core().at_full(tile.drawx(), tile.drawy(), 0.0, arc_core::graphics::color::Color::white, Some(Rc::new(tile.block())));
            crate::content::fx::Fx::upgrade_core_bloom().at_rot(tile.drawx(), tile.drawy(), tile.block().size.get() as f32);
            let next = NEXT_ITEMS.with(|n| n.borrow_mut().take());
            if let Some(next) = next {
                if let Some(core) = tile.team().core() {
                    core.items().as_ref().unwrap().set_module(&next);
                }
            }

            Events::fire(&BlockBuildEndEvent { tile: tile.clone(), unit: builder.cloned(), team: tile.team(), breaking: false, config: None });
        }
    }

    /// `beforePlaceBegan(Tile tile, Block previous)`
    pub fn before_place_began(this: &dyn BlockT, tile: &Rc<Tile>, _previous: Option<&'static dyn BlockT>) {
        if let Some(build) = tile.build() {
            if build.find_class::<CoreBuild>().is_some() {
                let items = build.items().as_ref().unwrap().copy();
                let state = Vars::state();
                if !state.rules.infinite_resources {
                    let mult = state.rules.build_cost_multiplier;
                    for s in this.requirements.borrow().iter() {
                        items.remove(s.item, (s.amount as f32 * mult) as i32);
                    }
                }
                NEXT_ITEMS.with(|n| *n.borrow_mut() = Some(items));
            }
        }
    }
}

/// `CoreBlock.CoreBuild`
pub struct CoreBuild {
    pub building: Building,
    /// the outer block (`CoreBlock.this`)
    pub outer: &'static CoreBlock,
    pub storage_capacity: Cell<i32>,
    pub no_effect: Cell<bool>,
    pub last_damage: Cell<&'static Team>,
    pub iframes: Cell<f32>,
    pub thruster_time: Cell<f32>,
    pub command_pos: Cell<Option<Vec2>>,
    pub cloud_seed: Cell<f32>,
    pub land_particle_timer: Cell<f32>,
}

impl std::ops::Deref for CoreBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(CoreBuild, building, CoreBuild::VT);

impl CoreBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        draw_light: Self::draw_light,
        is_commandable: |this| !std::ptr::eq(this.team(), Vars::state().rules.default_team) && Vars::state().rules.editor,
        can_unload: |this| this.block().unloadable.get() && Vars::state().rules.allow_core_unloaders,
        configured: Self::configured,
        damage_team: Self::damage_team,
        damage: Self::damage,
        created: Self::created,
        change_team_power: Self::change_team_power,
        sense: Self::sense,
        sense_content: Self::sense_content,
        update_tile: Self::update_tile,
        on_destroyed: Self::on_destroyed,
        after_destroyed: Self::after_destroyed,
        accept_item: Self::accept_item,
        get_maximum_accepted: Self::get_maximum_accepted,
        on_proximity_update: Self::on_proximity_update,
        handle_stack: Self::handle_stack,
        remove_stack: Self::remove_stack,
        on_removed: Self::on_removed,
        placed: Self::placed,
        item_taken: Self::item_taken,
        handle_item: Self::handle_item,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "CoreBuild".to_string(),
        get_command_position: |this| Self::of(this).command_pos.get(),
        on_command: |this, target| Self::of(this).command_pos.set(Some(target)),
        build_configuration: Self::build_configuration,
        should_hide_configure: |_, _| !Vars::state().rules.core_build_and_config,
        can_control_select: |_, player| player.is_player(),
        on_control_select: Self::on_control_select,
        play_destroy_sound: Self::play_destroy_sound,
        ..Building::VT
    };

    /// `buildConfiguration(Table table)`: the team selection of the cores of a `coreBuildAndConfig` map.
    fn build_configuration(this: &dyn Buildingc, table: &Rc<Table>) {
        let state = Vars::state();
        if !state.rules.core_build_and_config || (std::ptr::eq(this.team(), state.rules.default_team) && this.team().cores().len() == 1) {
            this.deselect();
            return;
        }

        let group = ButtonGroup::<ImageButton>::new();
        group.set_min_check_count(0);
        let cont = Table::create();
        cont.defaults().size(32.0);
        let weak = this.rc_buildingc().map(|b| Rc::downgrade(&b));

        for (i, team) in Team::base_teams().iter().flatten().copied().enumerate() {
            let button = cont
                .button_icon_style_size(Some(Tex::whiteui()), Styles::clear_togglei(), 24.0, Rc::new(|| {}))
                .group(&group)
                .get();
            {
                let (b, weak) = (Rc::downgrade(&button), weak.clone());
                button.changed(Rc::new(move || {
                    let (Some(b), Some(this)) = (b.upgrade(), weak.as_ref().and_then(|w| w.upgrade())) else { return };
                    if b.is_checked() {
                        this.configure(Some(crate::io::type_io::JObj::Int(team.id)));
                    }
                }));
            }
            button.change_style(|style| style.image_up_color = Some(team.color.get()));
            {
                let (b, weak) = (Rc::downgrade(&button), weak.clone());
                button.update(Rc::new(move || {
                    let (Some(b), Some(this)) = (b.upgrade(), weak.as_ref().and_then(|w| w.upgrade())) else { return };
                    b.set_checked(std::ptr::eq(this.team(), team));
                }));
            }

            if i % 3 == 2 {
                cont.row();
            }
        }

        let pane = ScrollPane::new_style(Some(cont), Styles::small_pane());
        pane.set_scrolling_disabled(true, false);
        pane.set_overscroll(false, false);
        table.add(pane).max_height(Scl::scl(40.0 * 2.0)).left();
        table.row();
    }

    /// `onControlSelect(Unit unit)`: respawns the player at this core.
    fn on_control_select(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) {
        if !unit.is_player() || !Self::of(this).outer.allow_spawn.get() {
            return;
        }
        let Some(player) = Groups::player().iter().find(|p| p.unit().is_some_and(|u| Rc::ptr_eq(&u, unit))) else { return };

        Fx::spawn().at_pos(&*player);
        if Vars::net().client() && Vars::player_opt().is_some_and(|p| Rc::ptr_eq(&p, &player)) {
            if let Some(input) = Vars::control().input_opt() {
                input.controlled_type.set(None);
            }
        }

        player.clear_unit();
        player.set_death_timer(PlayerComp::deathDelay + 1.0);
        Self::of(this).request_spawn(&player);
    }

    /// `playDestroySound()`
    fn play_destroy_sound(this: &dyn Buildingc) {
        let team = this.team();
        if team.data().cores.borrow().len() <= 1 && !Vars::headless() && Vars::player_opt().is_some_and(|p| std::ptr::eq(p.team(), team)) && Vars::state().rules.can_game_over {
            // play at full volume when doing a game over
            let block = this.block();
            let sound = block.destroy_sound.borrow().clone();
            sound.play_pan(
                block.destroy_sound_volume.get() * Core::audio().sfx_volume.get(),
                Mathf::random_range(block.destroy_pitch_min.get(), block.destroy_pitch_max.get()),
                0.0,
            );
        } else {
            (Building::VT.play_destroy_sound)(this);
        }
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        // draw thrusters when just landed
        if me.thruster_time.get() > 0.0 {
            let frame = me.thruster_time.get();

            Draw::alpha(1.0);
            Self::draw_thrusters(this, frame);
            Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
            Draw::alpha(arc_core::math::interp::pow4In.apply(frame));
            Self::draw_thrusters(this, frame);
            Draw::reset();

            this.draw_team_top();
        } else {
            (Building::VT.draw)(this);
        }
    }

    /// `drawThrusters(float frame)`
    pub fn draw_thrusters(this: &dyn Buildingc, frame: f32) {
        let o = Self::of(this).outer;
        let length = o.thruster_length.get() * (frame - 1.0) - 1.0 / 4.0;
        for i in 0..4 {
            let reg = if i >= 2 { o.thruster2.borrow() } else { o.thruster1.borrow() };
            let (dx, dy) = (Geometry::d4x(i) as f32 * length, Geometry::d4y(i) as f32 * length);
            Draw::rect_rot(&reg, this.x() + dx, this.y() + dy, (i * 90) as f32);
        }
    }

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        Drawf::light(this.x(), this.y(), this.block().light_radius.get(), &Pal::accent, 0.65 + Mathf::absin_time(20.0, 0.1));
    }

    /// The fields of a new `CoreBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> CoreBuild {
        let c: &'static dyn ContentT = outer;
        CoreBuild {
            building: Building::new_part(),
            outer: c.find_class::<CoreBlock>().expect("ClassCastException: not a CoreBlock"),
            storage_capacity: Cell::new(0),
            no_effect: Cell::new(false),
            last_damage: Cell::new(Team::derelict()),
            iframes: Cell::new(-1.0),
            thruster_time: Cell::new(0.0),
            command_pos: Cell::new(None),
            cloud_seed: Cell::new(0.0),
            land_particle_timer: Cell::new(0.0),
        }
    }

    /// `new CoreBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `((CoreBlock)block)`
    pub fn core_block(&self) -> &CoreBlock {
        self.outer
    }

    /// `requestSpawn(Player player)`
    pub fn request_spawn(&self, player: &Rc<dyn Playerc>) {
        let this_build = crate::gen_::Entityc::rc_buildingc(self).expect("building");
        // do not try to respawn in unsupported environments at all
        let unit_type = self.core_block().unit_type.get().expect("NullPointerException: CoreBlock.unitType");
        if !unit_type.supports_env(Vars::state().rules.env) || !self.outer.allow_spawn.get() {
            return;
        }

        crate::gen_::call::Call::player_spawn(Some(this_build.tile()), Some(player.clone()));
    }

    /// `(CoreBuild)build`
    pub fn of(this: &dyn Buildingc) -> &CoreBuild {
        this.find_class::<CoreBuild>().expect("ClassCastException: not a CoreBuild")
    }

    /// `configured(Unit builder, Object value)`
    pub fn configured(this: &dyn Buildingc, builder: Option<&Rc<dyn Unitc>>, value: Option<&crate::io::type_io::JObj>) {
        (Building::VT.configured)(this, builder, value);
        let state = Vars::state();
        let Some(crate::io::type_io::JObj::Int(id)) = value else { return };
        if !state.rules.core_build_and_config {
            return;
        }

        let next = Team::get(*id);
        if let Some(b) = builder {
            if b.is_player() {
                b.set_team(next);
                if let Some(p) = b.get_player() {
                    if let Some(player) = (*p).controller_any().downcast_ref::<crate::gen_::Player>() {
                        player.set_player_team(next);
                    }
                }
            }
        }

        this.change_team(next);
    }

    /// `damage(Team source, float damage)`
    pub fn damage_team(this: &dyn Buildingc, source: Option<&'static Team>, damage: f32) {
        let me = Self::of(this);
        if me.iframes.get() > 0.0 {
            return;
        }
        if let Some(source) = source {
            if !std::ptr::eq(source, this.team()) {
                me.last_damage.set(source);
            }
        }
        (Building::VT.damage_team)(this, source, damage);
    }

    /// `damage(float amount)`
    pub fn damage(this: &dyn Buildingc, amount: f32) {
        if let (Some(p), Some(control)) = (Vars::player_opt(), Vars::control_opt()) {
            if std::ptr::eq(this.team(), p.team()) {
                *control.last_damaged_core.borrow_mut() = this.rc_buildingc();
                Events::fire_enum(Trigger::teamCoreDamage);
            }
        }
        (Building::VT.damage)(this, amount);
    }

    /// `created()`
    pub fn created(this: &dyn Buildingc) {
        (Building::VT.created)(this);
        this.block().configurable.set(Vars::state().rules.core_build_and_config);
        if let Some(me) = this.rc_buildingc() {
            Events::fire(&CoreChangeEvent { core: me });
        }
    }

    /// `changeTeam(Team next, boolean updatePower)`
    pub fn change_team_power(this: &dyn Buildingc, next: &'static Team, update_power: bool) {
        if std::ptr::eq(this.team(), next) {
            return;
        }
        let me = Self::of(this);
        let network = this.items().clone().expect("NullPointerException: items");
        let snapshot = network.copy();
        let total_capacity = me.storage_capacity.get();
        me.detach_storage(this, &snapshot, total_capacity, true);
        if me.shares_items(this) {
            let fresh = crate::world::modules::item_module::ItemModule::new();
            let cap = this.block().item_capacity.get();
            let mut i = 0;
            while let Some(item) = Vars::content().item(i) {
                let amount = std::cmp::min(cap, (snapshot.get(item) as f32 * cap as f32 / total_capacity as f32) as i32);
                fresh.set(item, amount);
                network.remove(item, amount);
                i += 1;
            }
            this.set_items(Some(fresh));
        }

        me.unregister(this);
        let existing = Vars::state().teams.cores(next).into_iter().find(|c| !std::ptr::addr_eq(Rc::as_ptr(c), this as *const dyn Buildingc));
        if let Some(existing) = existing {
            let mine = this.items().clone().unwrap();
            let theirs = existing.items().clone().unwrap();
            if !theirs.same(&mine) {
                theirs.add_module(&mine);
            }
        }

        (Building::VT.change_team_power)(this, next, update_power);
        this.on_proximity_update();
        if let Some(me_rc) = this.rc_buildingc() {
            Events::fire(&CoreChangeEvent { core: me_rc });
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::itemCapacity {
            return Self::of(this).storage_capacity.get() as f64;
        }
        if sensor == LAccess::maxUnits {
            return Units::get_cap(this.team()) as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `sense(Content content)`
    pub fn sense_content(this: &dyn Buildingc, content: &'static dyn ContentT) -> f64 {
        if let Some(ty) = content.find_class::<crate::type_::unit_type::UnitType>() {
            return this.team().data().count_type(ty.this()) as f64;
        }
        (Building::VT.sense_content)(this, content)
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        this.block().configurable.set(Vars::state().rules.core_build_and_config);
        me.iframes.set(me.iframes.get() - Time::get().delta);
        me.thruster_time.set(me.thruster_time.get() - Time::get().delta / 90.0);
    }

    /// `onDestroyed()`
    pub fn on_destroyed(this: &dyn Buildingc) {
        let state = Vars::state();
        if state.rules.core_capture {
            Damage::dynamic_explosion(this.x(), this.y(), 0.0, 0.0, 0.0, Vars::tilesize as f32 * this.block().size.get() as f32 / 2.0, state.rules.damage_explosions);
            crate::content::fx::Fx::command_send().at_rot(this.x(), this.y(), 140.0);
            if !Vars::headless() {
                this.play_destroy_sound();
            }
        } else {
            (Building::VT.on_destroyed)(this);
        }

        crate::entities::effect_class::Effect::shockwave_dust_density(this.x(), this.y(), 40.0 + this.block().size.get() as f32 * Vars::tilesize as f32, 0.5);
        crate::content::fx::Fx::core_explosion().at_color(this.x(), this.y(), this.team().color.get());

        // add a spawn to the map for future reference - waves should be disabled, so it shouldn't matter
        let state = Vars::state();
        if state.is_campaign()
            && std::ptr::eq(this.team(), state.rules.wave_team)
            && Vars::state().teams.cores(this.team()).len() <= 1
            && Vars::spawner().count_spawns() == 0
            && state.rules.sector.as_ref().is_some_and(|s| s.planet.enemy_core_spawn_replace.get())
        {
            // do not recache
            let tile = this.tile();
            tile.set_overlay_quiet(crate::content::blocks::Blocks::spawn());

            if !Vars::spawner().has_spawn(&tile) {
                Vars::spawner().add_spawn(tile);
            }
        }

        if let Some(me) = this.rc_buildingc() {
            Events::fire(&CoreChangeEvent { core: me });
        }
    }

    /// `afterDestroyed()`
    pub fn after_destroyed(this: &dyn Buildingc) {
        (Building::VT.after_destroyed)(this);
        let me = Self::of(this);
        if Vars::state().rules.core_capture && !Vars::net().client() {
            let tile = this.tile();
            let block = this.block();
            tile.set_block_team(block.this(), me.last_damage.get());
            if let Some(b) = tile.build() {
                if let Some(c) = b.find_class::<CoreBuild>() {
                    c.iframes.set(me.outer.capture_invicibility.get());
                }
            }
            if Vars::net().server() {
                let last = me.last_damage.get();
                Time::run(0.0, move || tile.set_net(block, last, 0));
            }
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        Vars::state().rules.core_incinerates || this.items().as_ref().unwrap().get(item) < this.get_maximum_accepted(item)
    }

    /// `getMaximumAccepted(Item item)`
    pub fn get_maximum_accepted(this: &dyn Buildingc, _item: &'static Item) -> i32 {
        if Vars::state().rules.core_incinerates { i32::MAX / 2 } else { Self::of(this).storage_capacity.get() }
    }

    /// `owns(Building tile)`
    pub fn owns(this: &dyn Buildingc, tile: &Rc<dyn Buildingc>) -> bool {
        Self::owns_core(this, tile)
    }

    /// `owns(Building core, Building tile)`
    pub fn owns_core(core: &dyn Buildingc, tile: &Rc<dyn Buildingc>) -> bool {
        let Some(b) = tile.find_class::<StorageBuild>() else { return false };
        let merge = (tile.block() as &dyn ContentT).find_class::<StorageBlock>().is_some_and(|s| s.core_merge.get());
        let linked = b.linked_core.borrow();
        merge && match &*linked {
            None => true,
            Some(l) => std::ptr::addr_eq(Rc::as_ptr(l), core as *const dyn Buildingc),
        }
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);
        let state = Vars::state();
        let tile = this.tile();
        let me_rc = this.rc_buildingc().expect("core");

        for other in state.teams.cores(this.team()) {
            if !Rc::ptr_eq(&other.tile(), &tile) {
                this.set_items(other.items());
            }
        }

        state.teams.register_core(me_rc.clone());

        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let mut cap = this.block().item_capacity.get();
        for e in proximity.iter() {
            if Self::owns(this, e) {
                cap += e.block().item_capacity.get();
            }
        }
        me.storage_capacity.set(cap);

        let items = this.items().clone().expect("NullPointerException: items");
        for t in proximity.iter().filter(|t| Self::owns(this, t)) {
            let ti = t.items().clone();
            if let Some(ti) = &ti {
                if !ti.same(&items) && !Vars::world().is_generating() {
                    items.add_module(ti);
                }
            }
            t.set_items(Some(items.clone()));
            if let Some(sb) = t.find_class::<StorageBuild>() {
                *sb.linked_core.borrow_mut() = Some(me_rc.clone());
            }
        }

        for other in state.teams.cores(this.team()) {
            if Rc::ptr_eq(&other.tile(), &tile) {
                continue;
            }
            let mut add = other.block().item_capacity.get();
            for e in other.proximity().iter() {
                if Self::owns_core(&*other, e) {
                    add += e.block().item_capacity.get();
                }
            }
            me.storage_capacity.set(me.storage_capacity.get() + add);
        }

        if !Vars::world().is_generating() {
            let mut i = 0;
            while let Some(item) = Vars::content().item(i) {
                items.set(item, std::cmp::min(items.get(item), me.storage_capacity.get()));
                i += 1;
            }
        }

        for other in state.teams.cores(this.team()) {
            if let Some(oc) = other.find_class::<CoreBuild>() {
                oc.storage_capacity.set(me.storage_capacity.get());
            }
        }
    }

    /// `handleStack(Item item, int amount, Teamc source)`
    pub fn handle_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, source: Option<&dyn Teamc>) {
        let me = Self::of(this);
        let incinerate = me.outer.incinerate_non_buildable.get() && !item.buildable.get();
        let real_amount = if incinerate { 0 } else { std::cmp::min(amount, me.storage_capacity.get() - this.items().as_ref().unwrap().get(item)) };
        (Building::VT.handle_stack)(this, item, real_amount, source);

        let state = Vars::state();
        if std::ptr::eq(this.team(), state.rules.default_team) && state.is_campaign() {
            if !incinerate {
                if let Some(sector) = state.rules.sector.as_ref() {
                    sector.info.borrow_mut().handle_core_item(item, amount);
                }
            }

            if real_amount == 0 && this.was_visible() {
                crate::content::fx::Fx::core_burn().at(this.x(), this.y());
            }
        }
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let result = (Building::VT.remove_stack)(this, item, amount);

        let state = Vars::state();
        if std::ptr::eq(this.team(), state.rules.default_team) && state.is_campaign() {
            if let Some(sector) = state.rules.sector.as_ref() {
                sector.info.borrow_mut().handle_core_item(item, -result);
            }
        }

        result
    }

    /// `itemTaken(Item item)`
    pub fn item_taken(this: &dyn Buildingc, item: &'static Item) {
        let state = Vars::state();
        if state.is_campaign() && std::ptr::eq(this.team(), state.rules.default_team) {
            // update item taken amount
            if let Some(sector) = state.rules.sector.as_ref() {
                sector.info.borrow_mut().handle_core_item(item, -1);
            }
        }
    }

    /// `onRemoved()`
    pub fn on_removed(this: &dyn Buildingc) {
        let me = Self::of(this);
        let shared = me.shares_items(this);
        let items = this.items().clone().expect("NullPointerException: items");
        let total = if shared {
            me.storage_capacity.get()
        } else {
            let mut sum = 0;
            for e in this.proximity().iter() {
                if Self::owns(this, e) && e.items().as_ref().is_some_and(|i| i.same(&items)) {
                    sum += e.block().item_capacity.get();
                }
            }
            sum
        };
        me.detach_storage(this, &items.copy(), total, shared);
        me.unregister(this);
    }

    /// @return whether another core of this team uses the same item module.
    /// `sharesItems()`
    pub fn shares_items(&self, this: &dyn Buildingc) -> bool {
        let mine = this.items();
        Vars::state().teams.cores(this.team()).iter().any(|c| !std::ptr::addr_eq(Rc::as_ptr(c), this as *const dyn Buildingc) && match (&mine, &c.items()) {
            (Some(a), Some(b)) => a.same(b),
            _ => false,
        })
    }

    /// Unlinks all storage linked to this core. Each one gets its share of the snapshot, proportional to its capacity.
    /// @param subtract whether to remove each share from the network, so items are not duplicated.
    /// `detachStorage(ItemModule snapshot, int totalCapacity, boolean subtract)`
    pub fn detach_storage(&self, this: &dyn Buildingc, snapshot: &crate::world::modules::item_module::ItemModule, total_capacity: i32, subtract: bool) {
        if total_capacity <= 0 {
            return;
        }
        let network = this.items().clone().expect("NullPointerException: items");
        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        for t in proximity {
            if !(Self::owns(this, &t) && t.items().as_ref().is_some_and(|i| i.same(&network))) {
                continue;
            }
            let Some(ent) = t.find_class::<StorageBuild>() else { continue };
            *ent.linked_core.borrow_mut() = None;
            let fresh = crate::world::modules::item_module::ItemModule::new();
            let cap = t.block().item_capacity.get();
            let mut i = 0;
            while let Some(item) = Vars::content().item(i) {
                let amount = (cap as f32).min(snapshot.get(item) as f32 * cap as f32 / total_capacity as f32) as i32;
                fresh.set(item, amount);
                if subtract {
                    network.remove(item, amount);
                }
                i += 1;
            }
            t.set_items(Some(fresh));
        }
    }

    /// Removes this core from its team's network and updates the remaining cores.
    /// `unregister()`
    pub fn unregister(&self, this: &dyn Buildingc) {
        if let Some(me) = this.rc_buildingc() {
            Vars::state().teams.unregister_core(&me);
        }
        for other in Vars::state().teams.cores(this.team()) {
            other.on_proximity_update();
        }
    }

    /// `placed()`
    pub fn placed(this: &dyn Buildingc) {
        (Building::VT.placed)(this);
        if let Some(me) = this.rc_buildingc() {
            Vars::state().teams.register_core(me);
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        let state = Vars::state();
        let incinerate = me.outer.incinerate_non_buildable.get() && !item.buildable.get();
        if std::ptr::eq(this.team(), state.rules.default_team) {
            state.stats.core_item_increment(item);
        }

        if Vars::net().server() || !Vars::net().active() {
            if std::ptr::eq(this.team(), state.rules.default_team) && state.is_campaign() && !incinerate {
                if let Some(sector) = state.rules.sector.as_ref() {
                    sector.info.borrow_mut().handle_core_item(item, 1);
                }
            }

            if this.items().as_ref().unwrap().get(item) >= me.storage_capacity.get() || incinerate {
                // create item incineration effect at random intervals
                if !me.no_effect.get() {
                    StorageBlock::incinerate_effect(this, source);
                }
                me.no_effect.set(false);
            } else {
                (Building::VT.handle_item)(this, source, item);
            }
        } else if ((state.rules.core_incinerates && this.items().as_ref().unwrap().get(item) >= me.storage_capacity.get()) || incinerate) && !me.no_effect.get() {
            StorageBlock::incinerate_effect(this, source);
            me.no_effect.set(false);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        TypeIO::write_vec_nullable(write, Self::of(this).command_pos.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            Self::of(this).command_pos.set(TypeIO::read_vec_nullable(read));
        }
    }
}

#[allow(unused_variables)]
impl CoreBlock {

    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<CoreBlock>().expect("ClassCastException: not a CoreBlock");
        let Some(tile) = crate::vars::Vars::world().tile(x, y) else { return };
        let team = crate::vars::Vars::player().team();

        if !this_.can_place_on(&tile, team, rotation) {
            let state = crate::vars::Vars::state();
            let key = if this_.is_first_tier.get() {
                // TODO better message
                "bar.corefloor"
            } else if team.core().is_some_and(|c| c.items().as_ref().is_some_and(|m| m.has_stacks_mult(&this_.requirements.borrow(), state.rules.build_cost_multiplier))) || state.rules.infinite_resources {
                "bar.corereq"
            } else {
                "bar.noresources"
            };
            this_.draw_place_text(&arc_core::core::Core::bundle().get(key), x, y, valid);
        }
    }

}

#[allow(unused_variables)]
impl CoreBlock {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<CoreBlock>().expect("ClassCastException: not a CoreBlock");
        a.add_bar("capacity", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.capacity", &[arc_core::rt::message_format::FmtArg::Str(crate::core::ui::UI::format_amount(CoreBuild::of(&*e1).storage_capacity.get() as i64))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::items),
                std::rc::Rc::new(move || {
                    let unlocked = crate::vars::Vars::content().items().into_iter().filter(|i| crate::ctype::unlockable_content::UnlockableExt::unlocked_now(*i)).count() as f32;
                    e2.items().as_ref().map_or(0, |i| i.total()) as f32 / (CoreBuild::of(&*e2).storage_capacity.get() as f32 * unlocked)
                }),
            ))
        }));
    }

}

#[allow(unused_variables)]
impl CoreBlock {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<CoreBlock>().expect("ClassCastException: not a CoreBlock");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ut = a.unit_type.get().expect("unitType");
        stats.add(Stat::unitType(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            use arc_core::util::scaling::Scaling;
            use crate::ctype::unlockable_content::UnlockableExt;
            let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = ut;
            table.row();
            table.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), |b| {
                b.image_region(&u.unlockable_part().ui_icon.borrow().clone().unwrap_or_default()).size(40.0).pad(10.0).left().scaling(Scaling::fit);
                b.table_cons(|info| {
                    info.add_str(&u.unlockable_part().localized_name.borrow()).left();
                    if arc_core::core::Core::settings().get_bool("console") {
                        info.row();
                        info.add_str(&u.unlockable_part().name).left().color(&arc_core::graphics::color::Color::lightGray);
                    }
                });
                b.button("?", Some(std::rc::Rc::new(move || {
                    if let Some(c) = crate::vars::Vars::ui().content.borrow().as_ref() {
                        c.show(u);
                    }
                }))).style_button(&crate::ui::styles::Styles::flat_bordert()).size(40.0).pad(10.0).right().grow().visible_by(std::rc::Rc::new(move || u.unlocked_now()));
            })
            .grow_x()
            .pad(5.0)
            .row();
        }));
    }

}

impl CoreBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        let same_items = |b: &Rc<dyn Buildingc>| match (b.items().as_ref(), this.items().as_ref()) {
            (Some(a), Some(c)) => a.same(c),
            _ => false,
        };
        // do not draw a pointless single outline when there's no storage
        let cores = Vars::state().teams.cores(Teamc::team(this));
        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        if cores.len() <= 1 && !proximity.iter().any(&same_items) {
            return;
        }

        Lines::stroke_color(1.0, &crate::graphics::pal::Pal::accent);
        let ts = Vars::tilesize as f32;
        let outline = |b: &Rc<dyn Buildingc>| {
            for i in 0..4 {
                let p = arc_core::math::geom::geometry::Geometry::d8edge(i);
                let offset = -((b.block().size.get() - 1).max(0) as f32) / 2.0 * ts;
                Draw::rect_name_rot("block-select", Posc::x(&**b) + offset * p.x as f32, Posc::y(&**b) + offset * p.y as f32, (i * 90) as f32);
            }
        };
        for core in cores.iter() {
            outline(core);
            let prox: Vec<Rc<dyn Buildingc>> = core.proximity().iter().cloned().collect();
            for storage in prox.iter().filter(|s| match (s.items().as_ref(), this.items().as_ref()) { (Some(a), Some(c)) => a.same(c), _ => false }) {
                outline(storage);
            }
        }
        Draw::reset();
    }
}

// region launch animation (`CoreBuild implements LaunchAnimator`)

/// `CoreBlock.cloudScaling, cfinScl, cfinOffset, calphaFinOffset, cloudAlpha`
pub const CLOUD_SCALING: f32 = 1700.0;
pub const CFIN_SCL: f32 = -2.0;
pub const CFIN_OFFSET: f32 = 0.3;
pub const CALPHA_FIN_OFFSET: f32 = 0.25;
pub const CLOUD_ALPHA: f32 = 0.81;
pub const CLOUD_ALPHAS: [f32; 6] = [0.0, 0.5, 1.0, 0.1, 0.0, 0.0];
pub const THRUSTER_SIZES: [f32; 14] = [0.0, 0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0];

/// The `LaunchAnimator` view of a core building (`renderer.showLanding(core)` takes an `Rc<dyn LaunchAnimator>`).
pub struct CoreLaunch {
    pub build: Rc<dyn Buildingc>,
}

impl CoreLaunch {
    pub fn new(build: Rc<dyn Buildingc>) -> Rc<CoreLaunch> {
        Rc::new(CoreLaunch { build })
    }

    fn me(&self) -> &CoreBuild {
        CoreBuild::of(&*self.build)
    }

    /// `landMusic()`
    pub fn land_music(&self) -> Option<std::sync::Arc<arc_core::audio::music::Music>> {
        Some(self.me().outer.land_music.borrow().clone())
    }

    /// `drawLanding(float x, float y)`
    pub fn draw_landing(&self, x: f32, y: f32) {
        let this = &*self.build;
        let me = self.me();
        let o = me.outer;
        let renderer = Vars::renderer();
        let fin = renderer.get_land_time_in();
        let fout = 1.0 - fin;

        let scl = Scl::scl(4.0) / renderer.get_display_scale();
        let region = this.block().region.borrow().clone();
        let s = region.width as f32 * region.scl() * scl * 3.6 * arc_core::math::interp::pow2Out.apply(fout);
        let rotation = arc_core::math::interp::pow2In.apply(fout) * 135.0;
        // (no shake in this version, but the numbers are drawn)
        let shake = 0.0;
        let (x, y) = (x + Mathf::range(shake), y + Mathf::range(shake));
        let thrust_open = 0.25;
        let mut thruster_frame = if fin >= thrust_open { 1.0 } else { fin / thrust_open };
        let mut thruster_size = Mathf::sample(&THRUSTER_SIZES, fin);

        // when launching, thrusters stay out the entire time.
        if renderer.is_launching() {
            let i = &arc_core::math::interp::pow2Out;
            thruster_frame = i.apply(Mathf::clamp(fout * 13.0, 0.0, 1.0));
            thruster_size = i.apply(Mathf::clamp(fout * 9.0, 0.0, 1.0));
        }

        Draw::color_c(&Pal::lightTrail);
        // TODO spikier heat
        Draw::rect_name_wh("circle-shadow", x, y, s, s);

        Draw::scl_xy(scl, scl);

        // draw thruster flame
        let size = this.block().size.get() as f32;
        let strength = (1.0 + (size - 3.0) / 2.5) * scl * thruster_size * (0.95 + Mathf::absin_time(2.0, 0.1));
        let offset = (size - 3.0) * 3.0 * scl;

        for i in 0..4 {
            let mut v = Vec2::default();
            v.trns(i as f32 * 90.0 + rotation, 1.0);

            v.set_length((size * Vars::tilesize as f32 / 2.0 + 1.0) * scl + strength * 2.0 + offset);
            Draw::color_c(&this.team().color.get());
            Fill::circle(v.x + x, v.y + y, 6.0 * strength);

            v.set_length((size * Vars::tilesize as f32 / 2.0 + 1.0) * scl + strength * 0.5 + offset);
            Draw::color_c(&Color::white);
            Fill::circle(v.x + x, v.y + y, 3.5 * strength);
        }

        self.draw_landing_thrusters(x, y, rotation, thruster_frame);

        Drawf::spin_sprite(&region, x, y, rotation);

        Draw::alpha(arc_core::math::interp::pow4In.apply(thruster_frame));
        self.draw_landing_thrusters(x, y, rotation, thruster_frame);
        Draw::alpha(1.0);

        let team_regions = this.block().team_regions.borrow();
        let team_region = team_regions.get(this.team().id as usize).cloned();
        let default_region = this.block().team_region.borrow().clone();
        if let Some(tr) = &team_region {
            if tr.texture.as_ref().zip(default_region.texture.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) && tr.u == default_region.u && tr.v == default_region.v {
                Draw::color_c(&this.team().color.get());
            }
            Drawf::spin_sprite(tr, x, y, rotation);
        }
        let _ = o;

        Draw::color();
        Draw::scl_xy(1.0, 1.0);
        Draw::reset();
    }

    /// `drawLandingThrusters(float x, float y, float rotation, float frame)`
    fn draw_landing_thrusters(&self, x: f32, y: f32, rotation: f32, frame: f32) {
        let o = self.me().outer;
        let length = o.thruster_length.get() * (frame - 1.0) - 1.0 / 4.0;
        let alpha = Draw::get_color_alpha();

        // two passes for consistent lighting
        for j in 0..2 {
            for i in 0..4 {
                let reg = if i >= 2 { o.thruster2.borrow() } else { o.thruster1.borrow() };
                let mut rot = (i * 90) as f32 + rotation % 90.0;
                let mut v = Vec2::default();
                v.trns(rot, length * Draw::xscl());

                // second pass applies extra layer of shading
                if j == 1 {
                    v.rotate(-90.0);
                    Draw::alpha((rotation % 90.0) / 90.0 * alpha);
                    rot -= 90.0;
                    Draw::rect_rot(&reg, x + v.x, y + v.y, rot);
                } else {
                    Draw::alpha(alpha);
                    Draw::rect_rot(&reg, x + v.x, y + v.y, rot);
                }
            }
        }
        Draw::alpha(1.0);
    }
}

impl crate::world::blocks::launch_animator::LaunchAnimator for CoreLaunch {
    fn draw_launch(&self) {
        let this = &*self.build;
        let me = self.me();
        let clouds = Core::assets().get_typed::<arc_core::graphics::texture::Texture>("sprites/clouds.png");
        let renderer = Vars::renderer();

        let fin = renderer.get_land_time_in();
        let camera_scl = renderer.get_display_scale();

        let fout = 1.0 - fin;
        let scl = Scl::scl(4.0) / camera_scl;
        let pfin = arc_core::math::interp::pow3Out.apply(fin);
        let pf = arc_core::math::interp::pow2In.apply(fout);

        // draw particles
        Draw::color_c(&Pal::lightTrail);
        let (x, y) = (this.x(), this.y());
        arc_core::math::angles::Angles::rand_len_vectors_fin(1, pfin, 100, 800.0 * scl * pfin, &mut |ax, ay, ffin, _ffout| {
            arc_core::graphics::g2d::lines::Lines::stroke(scl * ffin * pf * 3.0);
            arc_core::graphics::g2d::lines::Lines::line_angle(x + ax, y + ay, Mathf::angle(ax, ay), (ffin * 20.0 + 1.0) * scl);
        });
        Draw::color();

        self.draw_landing(x, y);

        Draw::color();
        Draw::mixcol_a(&Color::white, arc_core::math::interp::pow5In.apply(fout));

        // accent tint indicating that the core was just constructed
        if renderer.is_launching() {
            let f = Mathf::clamp(1.0 - fout * 12.0, 0.0, 1.0);
            if f > 0.001 {
                Draw::mixcol_a(&Pal::accent, f);
            }
        }

        // draw clouds
        let cloud_color = Vars::state().rules.cloud_color;
        if cloud_color.a > 0.0001 {
            let scaling = CLOUD_SCALING;
            let sscl = (1.0 + Mathf::clamp(fin + CFIN_OFFSET, 0.0, 1.0) * CFIN_SCL).max(0.0) * camera_scl;

            let cam = Core::camera();
            let mut tr = TextureRegion::new_texture(&clouds);
            tr.set_uv(
                (cam.position.x - cam.width / 2.0 * sscl) / scaling,
                (cam.position.y - cam.height / 2.0 * sscl) / scaling,
                (cam.position.x + cam.width / 2.0 * sscl) / scaling,
                (cam.position.y + cam.height / 2.0 * sscl) / scaling,
            );

            tr.scroll(10.0 * me.cloud_seed.get(), 10.0 * me.cloud_seed.get());

            Draw::alpha(Mathf::sample(&CLOUD_ALPHAS, fin + CALPHA_FIN_OFFSET) * CLOUD_ALPHA);
            Draw::mixcol_a(&cloud_color, cloud_color.a);
            Draw::rect_wh(&tr, cam.position.x, cam.position.y, cam.width, cam.height);
            Draw::reset();
        }
    }

    fn begin_launch(&self, launching: bool) {
        let this = &*self.build;
        let me = self.me();
        me.cloud_seed.set(Mathf::random());
        if launching {
            crate::content::fx::Fx::core_launch_construct().at_rot(this.x(), this.y(), this.block().size.get() as f32);
        }

        if !Vars::headless() {
            let (sound, vol) = if launching { (me.outer.launch_sound.borrow().clone(), me.outer.launch_sound_volume.get()) } else { (me.outer.land_sound.borrow().clone(), me.outer.land_sound_volume.get()) };
            let cam = Core::camera().position;
            sound.at_volume(cam.x, cam.y, 1.0, vol);
            // Add fade-in and fade-out foreground when landing or launching.
            let image = arc_core::scene::ui::image::Image::new();
            image.set_touchable(arc_core::scene::event::touchable::Touchable::disabled);
            image.set_fill_parent(true);
            let iw = Rc::downgrade(&image);
            image.update(Rc::new(move || {
                if let Some(i) = iw.upgrade() {
                    i.to_front();
                    if let Some(lf) = Vars::ui().loadfrag.borrow().as_ref() {
                        lf.to_front();
                    }
                    if Vars::state().is_menu() {
                        i.remove();
                    }
                }
            }));
            let dur = self.launch_duration();
            if Vars::renderer().is_launching() {
                let margin = 30.0;
                let mut c = image.color();
                c.a = 0.0;
                image.set_color(&c);
                image.actions(vec![
                    Actions::delay((dur - margin) / 60.0),
                    Actions::fade_in_interp(margin / 60.0, Some(&arc_core::math::interp::pow2In)),
                    Actions::delay(6.0 / 60.0),
                    Actions::remove(),
                ]);
                Core::scene().add(image);
            } else {
                let mut c = image.color();
                c.a = 1.0;
                image.set_color(&c);
                image.actions(vec![Actions::fade_out(35.0 / 60.0), Actions::remove()]);
                Core::scene().add(image);

                let build = self.build.clone();
                Time::run(dur, move || {
                    let me = CoreBuild::of(&*build);
                    me.outer.launch_effect.get().at_pos(&*build);
                    crate::entities::effect_class::Effect::shake(5.0, 5.0, &*build);
                    me.thruster_time.set(1.0);

                    let state = Vars::state();
                    if state.is_campaign() && Vars::show_sector_land_info() {
                        if let Some(sector) = state.rules.sector.0.clone() {
                            if sector.preset.get().is_none_or(|p| p.show_sector_land_info.get()) {
                                let info = sector.info.borrow();
                                let res: String = info.resources.iter().map(|u| format!("{} ", UnlockableExt::emoji(*u))).collect();
                                Vars::ui().announce_duration(
                                    &format!("[accent]{}\n{}", sector.name(), if info.resources.is_empty() { String::new() } else { format!("[lightgray]{}[white] {}", Core::bundle().get("sectors.resources"), res.trim_end()) }),
                                    5.0,
                                );
                            }
                        }
                    }
                });
            }
        }
    }

    fn end_launch(&self) {}

    fn update_launch(&self) {
        let this = &*self.build;
        let me = self.me();
        let renderer = Vars::renderer();
        let in_ = renderer.get_land_time_in() * self.launch_duration();
        let tsize = Mathf::sample(&THRUSTER_SIZES, (in_ + 35.0) / self.launch_duration());

        me.land_particle_timer.set(me.land_particle_timer.get() + tsize * Time::get().delta);
        if me.land_particle_timer.get() >= 1.0 {
            let build = this;
            this.tile().get_linked_tiles(|t| {
                if Mathf::chance(0.4) {
                    // (the angle is drawn before the color)
                    let angle = arc_core::math::angles::Angles::angle(build.x(), build.y(), t.worldx(), t.worldy()) + Mathf::range(30.0);
                    let mut c = t.floor().map_color.get();
                    c.mul_f(1.5 + Mathf::range(0.15));
                    crate::content::fx::Fx::core_land_dust().at_rot_color(t.worldx(), t.worldy(), angle, c);
                }
            });

            me.land_particle_timer.set(0.0);
        }
    }

    fn launch_duration(&self) -> f32 {
        self.me().outer.land_duration.get()
    }

    fn zoom_launch(&self) -> f32 {
        let me = self.me();
        let cam = Core::camera();
        cam.position.set_xy(self.build.x(), self.build.y());
        me.outer.land_zoom_interp.get().apply_range(Scl::scl(me.outer.land_zoom_from.get()), Scl::scl(me.outer.land_zoom_to.get()), Vars::renderer().get_land_time_in())
    }
}

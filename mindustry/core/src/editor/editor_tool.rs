// port of: Mindustry-160.8/core/src/mindustry/editor/EditorTool.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::bresenham2::Bresenham2;
use arc_core::math::geom::geometry::d8;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::bits::Bits;
use arc_core::util::structs::Structs;

use crate::content::blocks::Blocks;
use crate::editor::draw_operation::DrawOperation;
use crate::game::team::Team;
use crate::gen_::{TileOp, TileOpData};
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;

arc_core::java_enum! {
    /// `EditorTool`
    pub enum EditorTool {
        zoom,
        pick,
        line,
        pencil,
        eraser,
        fill,
        spray,
    }
}

thread_local! {
    /// The current alternate placement mode (`mode`). -1 is the standard mode, no changes.
    static MODES: [Cell<i32>; 7] = const { [const { Cell::new(-1) }; 7] };
    /// `stack` of `fill`
    static FILL_STACK: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
}

type Tester<'a> = &'a dyn Fn(&Rc<Tile>) -> bool;
type Filler<'a> = &'a dyn Fn(&Rc<Tile>);

fn same(a: &dyn BlockT, b: &dyn BlockT) -> bool {
    crate::ctype::content::same(a, b)
}

impl EditorTool {
    pub const all: &'static [EditorTool] = <EditorTool as arc_core::rt::java::JavaEnum>::ALL;
    const SPRAY_CHANCE: f64 = 0.012;

    /// All the internal alternate placement modes of this tool.
    /// `altModes`
    pub fn alt_modes(self) -> &'static [&'static str] {
        match self {
            EditorTool::line => &["replace", "orthogonal"],
            EditorTool::pencil => &["replace", "square", "drawteams", "underliquid"],
            EditorTool::eraser => &["eraseores"],
            EditorTool::fill => &["replaceall", "fillteams", "fillerase", "fillcliffs", "fillunderliquid"],
            EditorTool::spray => &["replace"],
            _ => &[],
        }
    }

    /// Key to activate this tool.
    /// `key`
    pub fn key(self) -> KeyCode {
        match self {
            EditorTool::zoom => KeyCode::v,
            EditorTool::pick => KeyCode::i,
            EditorTool::line => KeyCode::l,
            EditorTool::pencil => KeyCode::b,
            EditorTool::eraser => KeyCode::e,
            EditorTool::fill => KeyCode::g,
            EditorTool::spray => KeyCode::r,
        }
    }

    /// The current alternate placement mode. -1 is the standard mode, no changes.
    /// `mode`
    pub fn mode(self) -> i32 {
        MODES.with(|m| m[self as usize].get())
    }

    /// `mode = value`
    pub fn set_mode(self, mode: i32) {
        MODES.with(|m| m[self as usize].set(mode));
    }

    /// Whether this tool causes canvas changes when touched.
    /// `edit`
    pub fn edit(self) -> bool {
        matches!(self, EditorTool::pencil | EditorTool::eraser | EditorTool::fill | EditorTool::spray)
    }

    /// Whether this tool should be dragged across the canvas when the mouse moves.
    /// `draggable`
    pub fn draggable(self) -> bool {
        matches!(self, EditorTool::pencil | EditorTool::eraser | EditorTool::spray)
    }

    /// `touched(int x, int y)`
    pub fn touched(self, x: i32, y: i32) {
        let editor = Vars::editor();
        match self {
            EditorTool::zoom | EditorTool::line => {}
            EditorTool::pick => {
                if !Structs::in_bounds(x, y, editor.width(), editor.height()) {
                    return;
                }

                let tile = editor.tile(x, y);
                let block = tile.block();
                let pick: &'static dyn BlockT = if same(block, Blocks::air()) || !block.in_editor.get() {
                    if same(tile.overlay.get(), Blocks::air()) { tile.floor.get() } else { tile.overlay.get() }
                } else {
                    block
                };
                editor.draw_block.set(pick);
                pick.editor_picked(&tile);
            }
            EditorTool::pencil => {
                let mode = self.mode();
                if mode == -1 {
                    // normal mode
                    editor.draw_blocks(x, y);
                } else if mode == 0 {
                    // replace mode
                    editor.draw_blocks_replace(x, y);
                } else if mode == 1 {
                    // square mode
                    editor.draw_blocks_full(x, y, true, false, &|_| true);
                } else if mode == 2 {
                    // draw teams
                    let team = editor.draw_team.get();
                    editor.draw_circle(x, y, &|tile| tile.set_team(team));
                } else if mode == 3 && !((editor.draw_block.get() as &dyn crate::ctype::content::ContentT).find_class::<Floor>().is_some_and(|f| f.is_liquid.get())) {
                    editor.draw_blocks_full(x, y, false, true, &|tile| tile.floor().is_liquid.get());
                }
            }
            EditorTool::eraser => {
                let mode = self.mode();
                editor.draw_circle(x, y, &|tile| {
                    if mode == -1 {
                        // erase block
                        tile.remove();
                    } else if mode == 0 {
                        // erase ore
                        tile.clear_overlay();
                    }
                });
            }
            EditorTool::fill => self.fill_touched(x, y),
            EditorTool::spray => {
                // floor spray
                if editor.draw_block.get().is_floor() {
                    let block = editor.draw_block.get();
                    editor.draw_circle(x, y, &|tile| {
                        if Mathf::chance(Self::SPRAY_CHANCE) {
                            tile.set_floor(block);
                        }
                    });
                } else if self.mode() == 0 {
                    // replace-only mode, doesn't affect air
                    editor.draw_blocks_tester(x, y, &|tile| Mathf::chance(Self::SPRAY_CHANCE) && !same(tile.block(), Blocks::air()));
                } else {
                    editor.draw_blocks_tester(x, y, &|_| Mathf::chance(Self::SPRAY_CHANCE));
                }
            }
        }
    }

    /// `touchedLine(int x1, int y1, int x2, int y2)`
    pub fn touched_line(self, x1: i32, y1: i32, x2: i32, y2: i32) {
        if self != EditorTool::line {
            return;
        }
        let editor = Vars::editor();
        let (mut x2, mut y2) = (x2, y2);
        let mode = self.mode();
        // straight
        if mode == 1 {
            if (x2 - x1).abs() > (y2 - y1).abs() {
                y2 = y1;
            } else {
                x2 = x1;
            }
        }

        Bresenham2::line_each(x1, y1, x2, y2, |x, y| {
            if mode == 0 {
                // replace
                editor.draw_blocks_replace(x, y);
            } else {
                // normal
                editor.draw_blocks(x, y);
            }
        });
    }

    /// `touched(int x, int y)` of `fill`
    fn fill_touched(self, x: i32, y: i32) {
        let editor = Vars::editor();
        let mode = self.mode();
        if !Structs::in_bounds(x, y, editor.width(), editor.height()) {
            return;
        }
        let tile = editor.tile(x, y);

        let draw_block = editor.draw_block.get();
        if draw_block.is_multiblock() && (mode == 0 || mode == -1) {
            // don't fill multiblocks, thanks
            EditorTool::pencil.touched(x, y);
            return;
        }

        // mode 0 or standard, fill everything with the floor/tile or replace it
        if mode == 0 || mode == -1 {
            // can't fill parts or multiblocks
            if tile.block().is_multiblock() {
                return;
            }

            let tester: Box<dyn Fn(&Rc<Tile>) -> bool>;
            let setter: Box<dyn Fn(&Rc<Tile>)>;

            if draw_block.is_overlay() {
                let dest = tile.overlay.get();
                if same(dest, draw_block) {
                    return;
                }
                tester = Box::new(move |t| same(t.overlay.get(), dest) && (t.floor().has_surface() || !t.floor().needs_surface.get()));
                setter = Box::new(move |t| t.set_overlay(draw_block));
            } else if draw_block.is_floor() {
                let dest = tile.floor.get();
                if same(dest, draw_block) {
                    return;
                }
                tester = Box::new(move |t| same(t.floor.get(), dest));
                setter = Box::new(move |t| {
                    t.set_floor(draw_block);
                    let is_overlay_floor = (t.overlay.get() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::overlay_floor::OverlayFloor>().is_some();
                    if !is_overlay_floor && !t.floor().supports_overlay.get() {
                        t.set_overlay(Blocks::air());
                    }
                });
            } else {
                let dest = tile.block();
                if same(dest, draw_block) {
                    return;
                }
                tester = Box::new(move |t| same(t.block(), dest));
                let team = editor.draw_team.get();
                setter = Box::new(move |t| t.set_block_team(draw_block, team));
            }

            let old_setter = setter;
            let setter = move |t: &Rc<Tile>| {
                let editor = Vars::editor();
                if draw_block.save_data.get() {
                    editor.add_tile_op(TileOp::get(t.xi(), t.yi(), DrawOperation::opData as i32, TileOpData::get(t.data.get(), t.floor_data.get(), t.overlay_data.get())));
                    editor.add_tile_op(TileOp::get(t.xi(), t.yi(), DrawOperation::opDataExtra as i32, t.extra_data.get()));
                }

                old_setter(t);

                if !draw_block.synthetic() && draw_block.save_config.get() {
                    let cfg = draw_block.last_config.borrow().clone();
                    draw_block.place_ended(t, None, editor.rotation.get(), cfg.as_ref());
                    editor.renderer.update_static(t.xi(), t.yi());
                }
            };

            // replace only when the mode is 0 using the specified functions
            Self::fill_region(x, y, mode == 0, &*tester, &setter);
        } else if mode == 1 {
            // mode 1 is team fill

            // only fill synthetic blocks, it's meaningless otherwise
            if tile.synthetic() {
                let dest = tile.team();
                if std::ptr::eq(dest, editor.draw_team.get()) {
                    return;
                }
                let team = editor.draw_team.get();
                Self::fill_region(x, y, true, &move |t| t.get_team_id() == dest.id && t.synthetic(), &move |t| t.set_team(team));
            }
        } else if mode == 2 {
            // erase mode
            if !same(tile.block(), Blocks::air()) {
                let dest = tile.block();
                Self::fill_region(x, y, false, &move |t| same(t.block(), dest), &|t| t.set_block(Blocks::air()));
            } else if !same(tile.overlay.get(), Blocks::air()) {
                let dest = tile.overlay.get();
                Self::fill_region(x, y, false, &move |t| same(t.overlay.get(), dest), &|t| t.set_overlay(Blocks::air()));
            }
            // else: trying to erase floor (no)
        } else if mode == 3 {
            // cliff fill
            if !tile.block().is_static() || same(tile.block(), Blocks::cliff()) {
                return;
            }
            let was_static = RefCell::new(Bits::with_bits(editor.width() * editor.height()));
            Self::fill_region(
                x,
                y,
                false,
                &|t| t.block().is_static() && !same(t.block(), Blocks::cliff()),
                &|t| {
                    let mut rotation = 0;
                    for i in 0..8 {
                        let other = Vars::world().tiles().get(t.xi() + d8[i].x, t.yi() + d8[i].y);
                        if other.is_some_and(|o| !o.block().is_static() && !was_static.borrow().get(o.array())) {
                            rotation |= 1 << i;
                        }
                    }

                    if rotation != 0 {
                        t.set_block(Blocks::cliff());
                    } else {
                        t.set_block(Blocks::air());
                        was_static.borrow_mut().set(t.array());
                    }

                    t.data.set(rotation as i8);
                },
            );
        } else if mode == 4 {
            // fill under liquid
            let f = (draw_block as &dyn crate::ctype::content::ContentT).find_class::<Floor>();
            if f.is_some_and(|f| !f.is_liquid.get()) {
                if !tile.floor().is_liquid.get() {
                    return;
                }

                let dest = tile.floor.get();
                let destoverlay = tile.overlay.get();

                // overlays can be rejected by the tile, leaving it unchanged
                Self::fill_region_tracked(
                    x,
                    y,
                    false,
                    true,
                    &move |t| same(t.floor.get(), dest) && same(t.overlay.get(), destoverlay),
                    &move |t| {
                        if !same(t.overlay.get(), draw_block) {
                            t.set_overlay(draw_block);
                        }
                    },
                );
            }
        }
    }

    /// `fill(int x, int y, boolean replace, Boolf<Tile> tester, Cons<Tile> filler)`
    fn fill_region(x: i32, y: i32, replace: bool, tester: Tester, filler: Filler) {
        Self::fill_region_tracked(x, y, replace, false, tester, filler);
    }

    /// `fill(int x, int y, boolean replace, boolean trackVisited, Boolf<Tile> tester, Cons<Tile> filler)`
    fn fill_region_tracked(x: i32, y: i32, replace: bool, track_visited: bool, tester: Tester, filler: Filler) {
        let editor = Vars::editor();
        let (width, height) = (editor.width(), editor.height());

        if replace {
            // just do it on everything
            for cx in 0..width {
                for cy in 0..height {
                    let tile = editor.tile(cx, cy);
                    if tester(&tile) {
                        filler(&tile);
                    }
                }
            }
        } else {
            // perform flood fill
            // track visited tiles when the filler may leave a tile unchanged
            let visited = RefCell::new(Bits::with_bits(width * height));
            let tracked_tester = |t: &Rc<Tile>| !visited.borrow().get(t.array()) && tester(t);
            let tracked_filler = |t: &Rc<Tile>| {
                visited.borrow_mut().set(t.array());
                filler(t);
            };
            let (tester, filler): (Tester, Filler) = if track_visited { (&tracked_tester, &tracked_filler) } else { (tester, filler) };

            let mut stack: Vec<i32> = FILL_STACK.with(|s| std::mem::take(&mut *s.borrow_mut()));
            stack.clear();
            stack.push(Point2::pack(x, y));

            while !stack.is_empty() && (stack.len() as i32) < width * height {
                let popped = stack.pop().unwrap();
                let x = Point2::x_of(popped) as i32;
                let y = Point2::y_of(popped) as i32;

                let mut x1 = x;
                while x1 >= 0 && tester(&editor.tile(x1, y)) {
                    x1 -= 1;
                }
                x1 += 1;
                let (mut span_above, mut span_below) = (false, false);
                while x1 < width && tester(&editor.tile(x1, y)) {
                    filler(&editor.tile(x1, y));

                    if !span_above && y > 0 && tester(&editor.tile(x1, y - 1)) {
                        stack.push(Point2::pack(x1, y - 1));
                        span_above = true;
                    } else if span_above && !tester(&editor.tile(x1, y - 1)) {
                        span_above = false;
                    }

                    if !span_below && y < height - 1 && tester(&editor.tile(x1, y + 1)) {
                        stack.push(Point2::pack(x1, y + 1));
                        span_below = true;
                    } else if span_below && y < height - 1 && !tester(&editor.tile(x1, y + 1)) {
                        span_below = false;
                    }
                    x1 += 1;
                }
            }
            stack.clear();
            FILL_STACK.with(|s| *s.borrow_mut() = stack);
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &Team) {}

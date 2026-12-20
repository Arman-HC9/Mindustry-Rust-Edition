// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/EffectsDialog.java

//! A browser of the effects usable by the logic `effect` instruction.
//!
//! Port notes: composition (a struct holding the `Rc<BaseDialog>` and a shared state). `withAllEffects` lists the `Fx` fields
//! by reflection in Java; the Rust `Fx` has no field list, so it is not ported.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::texture::Texture;
use crate::entities::effect_class::EffectT;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::AnyObj;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::event::click_listener::ClickListener;
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::time::Time;

use crate::content::blocks::Blocks;
use crate::game::event_type::ResizeEvent;
use crate::gen_::Tex;
use crate::logic::l_statement::bundle;
use crate::logic::logic_fx::{EffectEntry, LogicFx};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;

/// `EffectsDialog.BoundsBatch`: draws nothing, it only tracks the largest coordinate that was drawn
struct BoundsBatch {
    base: BatchBase,
    max: Cell<f32>,
}

impl BoundsBatch {
    fn new() -> BoundsBatch {
        BoundsBatch { base: BatchBase::default(), max: Cell::new(0.0) }
    }

    fn reset(&self) {
        self.max.set(0.0);
    }

    fn max(&self, xs: &[f32]) {
        for f in xs {
            if f.is_nan() {
                continue;
            }
            self.max.set(self.max.get().max(f.abs()));
        }
    }
}

impl Batch for BoundsBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, _texture: &Rc<Texture>, sprite_vertices: &[f32], offset: i32, count: i32) {
        let size = arc_core::graphics::g2d::sprite_batch::VERTEX_SIZE;
        let mut i = offset;
        while i < count {
            self.max(&[sprite_vertices[i as usize], sprite_vertices[i as usize + 1]]);
            i += size;
        }
    }

    fn draw_region(&self, _region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        let world_origin_x = x + origin_x;
        let world_origin_y = y + origin_y;
        let fx = -origin_x;
        let fy = -origin_y;
        let fx2 = width - origin_x;
        let fy2 = height - origin_y;
        let cos = Mathf::cos_deg(rotation);
        let sin = Mathf::sin_deg(rotation);
        let x1 = cos * fx - sin * fy + world_origin_x;
        let y1 = sin * fx + cos * fy + world_origin_y;
        let x2 = cos * fx - sin * fy2 + world_origin_x;
        let y2 = sin * fx + cos * fy2 + world_origin_y;
        let x3 = cos * fx2 - sin * fy2 + world_origin_x;
        let y3 = sin * fx2 + cos * fy2 + world_origin_y;

        self.max(&[x1, y1, x2, y2, x3, y3, x1 + (x3 - x2), y3 - (y2 - y1)]);
    }

    fn flush(&self) {}

    fn set_blending(&self, blending: Blending) {
        self.set_blending_base(blending);
    }
}

thread_local! {
    /// `bounds`
    static BOUNDS: Rc<BoundsBatch> = Rc::new(BoundsBatch::new());
}

/// `getData(Class<?> type)`
fn get_data(wants_block: bool) -> Option<AnyObj> {
    if wants_block {
        let router: &'static dyn crate::world::block::BlockT = Blocks::router();
        return Some(Rc::new(router));
    }
    None
}

/// `calculateSize(EffectEntry entry)`
fn calculate_size(entry: &mut EffectEntry) -> f32 {
    if entry.bounds >= 0.0 {
        return entry.bounds;
    }

    let effect: &'static dyn EffectT = entry.effect;
    // Java leaves `Core.batch` on the bounds batch when an effect throws; a panic here must not break all the rendering
    let prev = Core::batch();
    let result = arc_core::rt::throwable::try_catch(|| {
        effect.init();
        let bounds = BOUNDS.with(|b| b.clone());
        bounds.reset();
        Core::set_batch(bounds.clone());
        let data = get_data(entry.data);

        let lifetime = effect.lifetime.get();
        let rot = 1.0;
        let steps = 60;
        let seeds = 4;
        for _ in 0..seeds {
            for i in 0..=steps {
                effect.render(1, Color::white, i as f32 / steps as f32 * lifetime, lifetime, rot, 0.0, 0.0, data.clone());
            }
        }

        bounds.max.get() * 2.0
    });
    Core::set_batch(prev);
    match result {
        Ok(b) => {
            entry.bounds = b;
            b
        }
        // might crash with invalid data
        Err(_) => -1.0,
    }
}

/// the dialog's shared state
struct S {
    entries: Vec<RefCell<EffectEntry>>,
    listener: RefCell<Option<Rc<dyn Fn(&EffectEntry)>>>,
}

/// `EffectsDialog`
pub struct EffectsDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<S>,
}

impl EffectsDialog {
    /// `new EffectsDialog(Iterable<EffectEntry> entries)`
    pub fn with_entries(entries: Vec<EffectEntry>) -> EffectsDialog {
        let dialog = BaseDialog::new("Effects");
        let s = Rc::new(S { entries: entries.into_iter().map(RefCell::new).collect(), listener: RefCell::new(None) });

        dialog.add_close_button();
        dialog.make_button_overlay();
        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            let run: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::setup(&s2, &d);
                }
            });
            BaseDialog::on_resize(&(dialog.dialog.self_ref()), run.clone());
            let r2 = run.clone();
            dialog.shown(Rc::new(move || r2()));
        }

        Self::setup(&s, &dialog);
        let _ = Events::fire::<ResizeEvent>;
        EffectsDialog { dialog, s }
    }

    /// `new EffectsDialog()`
    pub fn new() -> EffectsDialog {
        Self::with_entries(LogicFx::entries())
    }

    /// `show(Cons<EffectEntry> listener)`
    pub fn show_listener(&self, listener: Rc<dyn Fn(&EffectEntry)>) {
        *self.s.listener.borrow_mut() = Some(listener);
        self.dialog.show();
    }

    /// `show()`
    pub fn show(&self) {
        *self.s.listener.borrow_mut() = None;
        self.dialog.show();
    }

    /// `setup()`
    fn setup(s: &Rc<S>, dialog: &Rc<BaseDialog>) {
        let size = 280.0;
        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(size + 12.0)) as i32).max(1);

        dialog.cont.clear_children();
        let s2 = s.clone();
        let dw = Rc::downgrade(dialog);
        dialog
            .cont
            .pane_cons(move |t| {
                let mut i = 0;
                for (idx, entry) in s2.entries.iter().enumerate() {
                    let bounds = calculate_size(&mut entry.borrow_mut());

                    if bounds <= 0.0 {
                        continue;
                    }

                    let cl = Rc::new(ClickListener::new());
                    let cell = EffectCell::new(s2.clone(), idx, cl.clone());
                    let label_table = Table::create();
                    let name = entry.borrow().name.clone();
                    label_table.add_str(&bundle(&name)).grow().label_align(Align::bottomLeft).style_label(&Styles::outline_label()).bottom().left();

                    let a = t.stack(vec![cell as ElementRef, label_table as ElementRef]).size(size).get();
                    {
                        let (s3, dw) = (s2.clone(), dw.clone());
                        a.clicked(Rc::new(move || {
                            let l = s3.listener.borrow().clone();
                            if let Some(l) = l {
                                l(&s3.entries[idx].borrow());
                                if let Some(d) = dw.upgrade() {
                                    d.hide();
                                }
                            }
                        }));
                    }
                    a.add_listener(cl);
                    let s4 = s2.clone();
                    a.add_listener(Rc::new(HandCursorListener::new_enabled(Rc::new(move || s4.listener.borrow().is_some()), true)));

                    i += 1;
                    if i % cols == 0 {
                        t.row();
                    }
                }
            })
            .grow()
            .scroll_x(false);
    }
}

impl Default for EffectsDialog {
    fn default() -> Self {
        Self::new()
    }
}

/// `EffectsDialog.EffectCell`
struct EffectCell {
    element: arc_core::scene::element::BaseElement,
    s: Rc<S>,
    index: usize,
    size: Cell<f32>,
    id: Cell<i32>,
    time: Cell<f32>,
    lifetime: Cell<f32>,
    rotation: Cell<f32>,
    data: Option<AnyObj>,
    cl: Rc<ClickListener>,
}

arc_core::impl_element!(EffectCell, element, EffectCell::VT);

impl EffectCell {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.dialogs.EffectsDialog$EffectCell", draw: Self::draw, act: Self::act, ..arc_core::scene::element::BaseElement::VT };

    fn new(s: Rc<S>, index: usize, cl: Rc<ClickListener>) -> Rc<EffectCell> {
        let (lifetime, data) = {
            let e = s.entries[index].borrow();
            (e.effect.lifetime.get(), get_data(e.data))
        };
        new_element(EffectCell {
            element: arc_core::scene::element::BaseElement::new(),
            s,
            index,
            size: Cell::new(-1.0),
            id: Cell::new(1),
            time: Cell::new(0.0),
            lifetime: Cell::new(lifetime),
            rotation: Cell::new(1.0),
            data,
            cl,
        })
    }

    fn c(this: &dyn Element) -> &EffectCell {
        this.find_class::<EffectCell>().expect("EffectCell")
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        let c = Self::c(this);
        if c.size.get() < 0.0 {
            c.size.set(calculate_size(&mut c.s.entries[c.index].borrow_mut()) + 1.0);
        }

        let mut color = this.color();
        color.from_hsv((Time::get().global_time * 2.0) % 360.0, 1.0, 1.0);
        this.set_color(&color);

        let (x, y, width, height) = (this.x(), this.y(), this.get_width(), this.get_height());
        if this.clip_begin(x, y, width, height) {
            Draw::colorl(if c.cl.is_over() && c.s.listener.borrow().is_some() { 0.4 } else { 0.5 });
            Draw::alpha(this.parent_alpha());
            Tex::alphaBg().draw(x, y, width, height);
            Draw::reset();
            Draw::flush();

            let scale = width / c.size.get();
            let saved = Draw::trans();
            {
                let mut m = Draw::trans();
                m.translate(x + width / 2.0, y + height / 2.0).scale(scale, scale);
                Draw::trans_set(&m);
            }
            Draw::flush();
            let effect: &'static dyn EffectT = c.s.entries[c.index].borrow().effect;
            c.lifetime.set(effect.render(c.id.get(), color, c.time.get(), c.lifetime.get(), c.rotation.get(), 0.0, 0.0, c.data.clone()));

            Draw::flush();
            Draw::trans_set(&saved);
            this.clip_end();
        }

        Lines::stroke_color(Scl::scl(3.0), &Color::black);
        Lines::rect(x, y, width, height);
        Draw::reset();
    }

    /// `act(float delta)`
    fn act(this: &dyn Element, delta: f32) {
        (arc_core::scene::element::BaseElement::VT.act)(this, delta);
        let c = Self::c(this);

        c.time.set(c.time.get() + Time::get().delta);
        if c.time.get() >= c.lifetime.get() {
            c.id.set(c.id.get() + 1);
        }
        c.time.set(c.time.get() % c.lifetime.get());
    }
}

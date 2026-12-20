// port of: Mindustry-160.8/core/src/mindustry/entities/comp/WorldLabelComp.java

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::align::Align;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::gen_::*;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;

/// Component/entity for labels in world space. Useful for servers. Does not save in files - create only on world load.
#[entity_def(WorldLabelc; serialize = false)]
#[implements(Posc, Drawc, Syncc)]
#[component(base = true)]
pub struct WorldLabelComp {
    #[init("sample text".to_string())]
    text: String,
    #[init(1.0)]
    font_size: f32,
    #[init(Layer::playerName + 1.0)]
    z: f32,
    /// Flags are packed into a byte for sync efficiency; see the flag static values.
    #[init(WorldLabelComp::flagBackground | WorldLabelComp::flagOutline)]
    flags: i8,
    /// If not null, this label gets set to the parent position with x, y used as offsets.
    parent: Option<Rc<dyn Posc>>,
    /// Duration in seconds. Ignored if negative
    #[transient]
    #[init(-1.0)]
    duration: f32,
    #[transient]
    expired: Option<Rc<dyn Fn()>>,
}

impl WorldLabelComp {
    pub const flagBackground: i8 = 1 << 0;
    pub const flagOutline: i8 = 1 << 1;
    pub const flagAlignLeft: i8 = 1 << 2;
    pub const flagAlignRight: i8 = 1 << 3;
    pub const flagAutoscale: i8 = 1 << 4;

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: WorldLabelc + ?Sized>(this: &E) -> f32 {
        if this.parent().is_some() {
            return f32::MAX;
        }
        this.text().encode_utf16().count() as f32 * 10.0 * this.font_size()
    }

    /// `update()`
    pub fn update<E: WorldLabelc + ?Sized>(this: &E) {
        if this.duration() >= 0.0 {
            this.set_duration(this.duration() - Time::get().delta / 60.0);
            if this.duration() <= 0.0 {
                Self::hide(this);
                if let Some(e) = this.expired() {
                    e();
                }
            }
        }
    }

    /// `draw()`
    pub fn draw<E: WorldLabelc + ?Sized>(this: &E) {
        let (mut x, mut y) = (this.x(), this.y());
        if let Some(p) = this.parent() {
            x += p.x();
            y += p.y();
        }
        let flags = this.flags() as i32;
        Self::draw_at(
            &this.text(),
            x,
            y,
            this.z(),
            flags,
            this.font_size(),
            Align::center,
            if flags & Self::flagAlignLeft as i32 != 0 {
                Align::left
            } else if flags & Self::flagAlignRight as i32 != 0 {
                Align::right
            } else {
                Align::center
            },
        );
    }

    /// `drawAt(String text, float x, float y, float layer, int flags, float fontSize, int align, int lineAlign)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_at(text: &str, mut x: f32, mut y: f32, layer: f32, flags: i32, font_size: f32, align: i32, line_align: i32) {
        Draw::z(layer);
        let z = Drawf::text();

        let font = if flags & Self::flagOutline as i32 != 0 { Fonts::outline() } else { Fonts::def() };
        let mut layout = GlyphLayout::new();

        let ints = font.uses_integer_positions();
        font.set_use_integer_positions(false);
        // Numbers below are obtained by the method of guessing and comparing results to regular labels.
        font.get_data().set_scale(0.25 * font_size / Scl::scl1() / if flags & Self::flagAutoscale as i32 != 0 { 0.2 * Vars::renderer().camerascale.get() + 0.05 } else { 1.0 });
        layout.set_text(&font, text);

        let border = if flags & Self::flagBackground as i32 != 0 { 1.0 } else { 0.0 };

        if Align::is_bottom(align) {
            y += layout.height + border * 1.5;
        } else if Align::is_top(align) {
            y -= border * 1.5;
        } else {
            y += layout.height / 2.0;
        }

        if Align::is_left(align) {
            x += layout.width / 2.0 + border;
        } else if Align::is_right(align) {
            x -= layout.width / 2.0 + border;
        }

        if flags & Self::flagBackground as i32 != 0 {
            Draw::color_rgba(0.0, 0.0, 0.0, 0.3);
            Fill::rect(x, y - layout.height / 2.0, layout.width + 2.0, layout.height + 3.0);
            Draw::color();
        }

        let tx = if Align::is_left(line_align) {
            -layout.width * 0.5
        } else if Align::is_right(line_align) {
            layout.width * 0.5
        } else {
            0.0
        };

        font.set_color(&Color::white);
        font.draw_wrap(text, x + tx, y, 0.0, line_align, false);

        Draw::reset();
        font.get_data().set_scale(1.0);
        font.set_color(&Color::white);
        font.set_use_integer_positions(ints);

        Draw::z(z);
    }

    /// Makes this label visible only to the specific player. This must be called instead of add().
    /// `show(Player player)`
    pub fn show<E: WorldLabelc + ?Sized>(this: &E, player: &dyn Playerc) {
        let con = player.con().clone();
        if this.added() || con.is_none() {
            return;
        }
        if let (Some(con), Some(me)) = (con, this.rc_syncc()) {
            con.data().local_entities.push(me);
            this.set_added(true);
        }
    }

    /// Hides this player-specific label. If you used {@link #show(Player)} previously, you must call this method instead of {@link #hide()}!
    /// `hide(Player player)`
    pub fn hide_player<E: WorldLabelc + ?Sized>(this: &E, player: &dyn Playerc) {
        let con = player.con().clone();
        if !this.added() || con.is_none() {
            return;
        }
        if let Some(con) = con {
            let id = this.id();
            con.data().local_entities.retain(|e| e.id() != id);
            crate::gen_::call::Call::remove_world_label_con(&*con, id);
            this.set_added(false);
        }
    }

    /// This MUST be called instead of remove()!
    /// `hide()`
    pub fn hide<E: WorldLabelc + ?Sized>(this: &E) {
        this.remove();
        crate::gen_::call::Call::remove_world_label(this.id());
    }
}

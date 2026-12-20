// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/PerformanceFragment.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::math::geom::rect::Rect;
use arc_core::scene::element::{Element, ElementExt, FnElement};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::strings::Strings;

use crate::core::perf_counter::PerfCounter;
use crate::graphics::pal::Pal;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;

/// `PerformanceFragment`
#[derive(Default)]
pub struct PerformanceFragment;

/// `color(PerfCounter counter)`: `counterToColor.get(counter, Color.white)`
fn color(counter: PerfCounter) -> Color {
    match counter {
        PerfCounter::buildingUpdate => Pal::items,
        PerfCounter::powerUpdate => Pal::powerLight,
        PerfCounter::unitUpdate => Color::royal,
        PerfCounter::ui => Pal::remove,
        PerfCounter::render => Pal::reactorPurple,
        PerfCounter::stateUpdate => Color::cyan,
        PerfCounter::other => Color::pink,
        PerfCounter::entityMisc => Color::sky,
        PerfCounter::bulletUpdate => Pal::redDust,
        _ => Color::white,
    }
}

impl PerformanceFragment {
    /// `new PerformanceFragment()`
    pub fn new() -> PerformanceFragment {
        PerformanceFragment
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        Table::fill_group_table(parent, None, |t| {
            let tw = Rc::downgrade(t);
            t.visible_by(Rc::new(move || {
                if let Some(t) = tw.upgrade() {
                    t.to_front();
                }
                Core::settings().get_bool("showperformance")
            }));
            t.base().touchable.set(Touchable::disabled);
            t.top().left();
            let outer = t
                .table_background_cons(Some(Styles::black8()), |i| {
                    i.margin(6.0);
                    i.add(Self::perf_bar()).size_wh(400.0, 50.0);
                })
                .pad_bottom(8.0);
            t.row();
            t.table_background_cons(Some(Styles::black8()), |i| {
                i.margin(3.0);
                i.left().top();
                let fscl = 1.0;
                i.defaults().left();
                let label_style = Styles::outline_label();
                for counter in PerfCounter::displayedCounters {
                    i.label(Rc::new(move || format!("{:?}: {}", counter, Strings::fixed(counter.value_ms(), 1))))
                        .style(Some(&*label_style as &dyn std::any::Any))
                        .color(&color(counter))
                        .with(|l| l.set_font_scale(fscl))
                        .row();
                }
                i.add_empty().height(30.0).row();
                for counter in PerfCounter::all {
                    if PerfCounter::displayedCounters.contains(&counter) {
                        continue;
                    }
                    i.label(Rc::new(move || format!("{:?}: {}", counter, Strings::fixed(counter.value_ms(), 1))))
                        .style(Some(&*label_style as &dyn std::any::Any))
                        .with(|l| l.set_font_scale(fscl))
                        .color(&color(counter))
                        .row();
                }
            })
            .left();
            outer.get().to_front();
        });
    }

    /// `PerformanceFragment.PerfBar`
    fn perf_bar() -> Rc<FnElement> {
        FnElement::new(|this| {
            let b = this.base();
            let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
            let mut mouse = Core::input().mouse();
            this.screen_to_local_coordinates(&mut mouse);
            mouse.add_xy(x, y);
            let mut sum = 0.0;
            for counter in PerfCounter::displayedCounters {
                sum += counter.value_ms();
            }
            let total = sum.max(PerfCounter::frame.value_ms());
            let mut accumulator = 0.0;
            let mut hovered: Option<PerfCounter> = None;

            Draw::color_c(&Color::darkGray);
            Fill::crect(x, y, width, height);

            for counter in PerfCounter::displayedCounters {
                let value = counter.value_ms();
                Draw::color_c(&color(counter));

                let (rx, ry, rw, rh) = (x + accumulator / total * width, y, width * value / total, height);
                Fill::crect(rx, ry, rw, rh);

                if Rect::contains_point_static(rx, ry, rw, rh, mouse.x, mouse.y) {
                    hovered = Some(counter);
                }

                accumulator += value;
            }

            Draw::color();

            if let Some(hc) = hovered {
                let offset = Scl::scl(30.0);
                let text = format!("{}: {}", Strings::insert_spaces(&Strings::capitalize(&format!("{:?}", hc))), Strings::fixed(hc.value_ms(), 1));
                let mut layout = GlyphLayout::new();
                layout.set_text(&Fonts::outline(), &text);

                Draw::color_rgba(0.0, 0.0, 0.0, 0.5);
                let pad = Scl::scl(4.0);
                Fill::crect(mouse.x + offset - pad, mouse.y - offset - layout.height - pad, layout.width + pad * 2.0, layout.height + pad * 2.0);
                Draw::color();
                Fonts::outline().draw(&text, mouse.x + offset, mouse.y - offset);
            }
        })
    }
}

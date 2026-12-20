// port of: Mindustry-160.8/core/src/mindustry/logic/GlobalVarsDialog.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::align::Align;

use crate::gen_::Tex;
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `GlobalVarsDialog`
pub struct GlobalVarsDialog {
    pub dialog: Rc<BaseDialog>,
}

impl GlobalVarsDialog {
    /// `new GlobalVarsDialog()`
    pub fn new() -> GlobalVarsDialog {
        let dialog = BaseDialog::new("@logic.globals");

        dialog.add_close_button();
        {
            let dw = Rc::downgrade(&dialog);
            let run: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::setup(&d);
                }
            });
            let r2 = run.clone();
            dialog.shown(Rc::new(move || r2()));
            BaseDialog::on_resize(&dialog.dialog.self_ref(), run);
        }
        GlobalVarsDialog { dialog }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>) {
        let pref_width = (Core::graphics().get_width() as f32 * 0.9 / Scl::scl(1.0) - 240.0).min(600.0);
        dialog.cont.clear_children();

        dialog
            .cont
            .pane_cons(move |t| {
                t.margin(10.0).margin_right(16.0);
                t.defaults().fill_x().fill_y();
                for entry in Vars::logic_vars().get_entries() {
                    if entry.name.starts_with("section") {
                        let color = Pal::accent;
                        t.add_str(&format!("@lglobal.{}", entry.name)).fill_x().center().label_align(Align::center).colspan(4).color(&color).pad_top(4.0).pad_bottom(2.0).row();
                        t.image(Some(Tex::whiteui())).height(4.0).color(&color).colspan(4).pad_bottom(8.0).row();
                    } else {
                        let var_color = Pal::gray;
                        let (stub, mul, pad) = (8.0, 0.5, 4.0);

                        let mut desc = entry.description.clone();
                        if desc.is_empty() {
                            desc = Core::bundle().get_or(&format!("lglobal.{}", entry.name), "");
                        }

                        let fdesc = desc;

                        let mut dark = var_color;
                        dark.mul_f(mul);
                        t.add(Image::new_drawable_color(Some(Tex::whiteui()), &dark)).width(stub);
                        let label = Label::new_style(Some(&format!(" {} ", entry.name)), Some(&Styles::outline_label()));
                        t.stack(vec![Image::new_drawable_color(Some(Tex::whiteui()), &var_color) as _, label as _]).pad_right(pad);

                        let mut dark2 = Pal::gray;
                        dark2.mul_f(mul);
                        t.add(Image::new_drawable_color(Some(Tex::whiteui()), &dark2)).width(stub);
                        t.table_background_cons(Some(Tex::pane()), move |out| {
                            out.add_str(&fdesc).style_label(&Styles::outline_label()).width(pref_width).pad_left(2.0).pad_right(2.0).wrap();
                        })
                        .pad_right(pad);

                        t.row();

                        t.add_empty().fill_x().colspan(4).height(4.0).row();
                    }
                }
                let _ = Color::white;
            })
            .grow();
    }
}

impl Default for GlobalVarsDialog {
    fn default() -> Self {
        Self::new()
    }
}

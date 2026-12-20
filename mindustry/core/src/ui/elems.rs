// port of: Mindustry-160.8/core/src/mindustry/ui/Elems.java

use std::rc::Rc;

use arc_core::func::boolp::Boolp;
use arc_core::func::boolc::Boolc;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::image::Image;

use crate::gen_::Tex;
use crate::ui::styles::Styles;

/// `Elems`
pub struct Elems;

impl Elems {
    /// Fancy check box with a background. Not a real check box.
    /// `check(String text, Boolp checked, Boolc listener)`
    pub fn check(text: &str, checked: Option<Boolp>, listener: Boolc) -> Rc<Button> {
        let current = checked.as_ref().is_some_and(|c| c());
        Self::check_full(text, current, checked, listener)
    }

    /// `check(String text, boolean checked, Boolc listener)`
    pub fn check_value(text: &str, checked: bool, listener: Boolc) -> Rc<Button> {
        Self::check_full(text, checked, None, listener)
    }

    /// `check(String text, boolean currentChecked, @Nullable Boolp checked, Boolc listener)`
    pub fn check_full(text: &str, current_checked: bool, checked: Option<Boolp>, listener: Boolc) -> Rc<Button> {
        let style = Styles::grayt();
        let b = Button::new_style(Rc::new(style.button.clone()));
        b.background(Some(Styles::gray_panel()));
        b.margin(10.0);

        let weak = Rc::downgrade(&b);
        b.add(Image::new())
            .update({
                let weak = weak.clone();
                move |i: &Image| {
                    if let Some(bx) = weak.upgrade() {
                        i.set_drawable(Some(if bx.is_over() {
                            if bx.is_checked() { Tex::checkOnOver() } else { Tex::checkOver() }
                        } else if bx.is_checked() {
                            Tex::checkOn()
                        } else {
                            Tex::checkOff()
                        }));
                    }
                }
            })
            .size(32.0)
            .pad_right(8.0)
            .pad_left(-4.0);

        b.add_str(text);
        b.set_checked(current_checked);

        if let Some(checked) = checked {
            let weak = weak.clone();
            b.update(Rc::new(move || {
                if let Some(bx) = weak.upgrade() {
                    bx.set_checked(checked());
                }
            }));
        }

        let weak2 = weak.clone();
        b.clicked(Rc::new(move || {
            if let Some(bx) = weak2.upgrade() {
                listener(bx.is_checked());
            }
        }));

        b.left();

        b
    }
}

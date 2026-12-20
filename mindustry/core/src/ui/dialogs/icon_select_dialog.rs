// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/IconSelectDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::scene::element::ElementExt;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::layout::scl::Scl;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::gen_::{Icon, Iconc, Tex};
use crate::graphics::pal::Pal;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `IconSelectDialog`
pub struct IconSelectDialog {
    pub dialog: Rc<Dialog>,
    consumer: Rc<RefCell<Rc<dyn Fn(i32)>>>,
}

impl IconSelectDialog {
    /// `new IconSelectDialog()`
    pub fn new() -> IconSelectDialog {
        Self::new_allow_locked(true)
    }

    /// `new IconSelectDialog(boolean allowLocked)`
    pub fn new_allow_locked(allow_locked: bool) -> IconSelectDialog {
        let dialog = Dialog::new("");
        let consumer: Rc<RefCell<Rc<dyn Fn(i32)>>> = Rc::new(RefCell::new(Rc::new(|_| arc_core::util::log::Log::info("you have mere seconds", &[]))));
        dialog.close_on_back();
        dialog.set_fill_parent(true);

        {
            let (consumer, dw) = (consumer.clone(), Rc::downgrade(&dialog));
            dialog.cont.pane_cons(move |t| {
                let t2 = t.clone();
                let (consumer, dw2) = (consumer.clone(), dw.clone());
                if let Some(d) = dw.upgrade() {
                    d.resized_invoke(true, Rc::new(move || {
                        let t = &t2;
                        t.clear_children();
                        t.margin_right(19.0);
                        t.defaults().size(48.0);

                        let hide = {
                            let dw = dw2.clone();
                            move || {
                                if let Some(d) = dw.upgrade() {
                                    d.hide();
                                }
                            }
                        };

                        {
                            let (hide, consumer) = (hide.clone(), consumer.clone());
                            t.button_icon_style(Icon::none(), Styles::flati(), Rc::new(move || {
                                hide();
                                (consumer.borrow().clone())(0);
                            }));
                        }

                        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(52.0)).min(20.0) as i32).max(1);

                        let mut i = 1;
                        for key in Vars::accessibleIcons {
                            if let Some(value) = Icon::icons().get(&key.to_string()).cloned() {
                                let (hide, consumer, key) = (hide.clone(), consumer.clone(), key.to_string());
                                t.button_icon_style(value, Styles::flati(), Rc::new(move || {
                                    hide();
                                    (consumer.borrow().clone())(Iconc::codes().get(&key));
                                }));
                            }

                            i += 1;
                            if i % cols == 0 {
                                t.row();
                            }
                        }

                        for ctype in Vars::defaultContentIcons {
                            t.row();
                            t.image_color(Some(Tex::whiteui()), Pal::accent).colspan(cols).grow_x().height(3.0);
                            t.row();

                            i = 0;
                            for c in Vars::content().get_by(*ctype).iter() {
                                let Some(u) = c.as_unlockable() else { continue };
                                if !u.is_hidden() && (allow_locked || UnlockableExt::unlocked(u)) {
                                    if let Some(ic) = u.ui_icon.borrow().clone() {
                                        let (hide, consumer) = (hide.clone(), consumer.clone());
                                        let ch = UnlockableExt::emoji_char(u);
                                        t.button_icon_style_size(Some(Rc::new(TextureRegionDrawable::new_region(&ic))), Styles::flati(), Vars::iconMed, Rc::new(move || {
                                            hide();
                                            (consumer.borrow().clone())(ch);
                                        }));
                                    }

                                    i += 1;
                                    if i % cols == 0 {
                                        t.row();
                                    }
                                }
                            }
                        }
                    }));
                }
            });
        }
        {
            let dw = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            })).size_wh(210.0, 64.0);
        }

        IconSelectDialog { dialog, consumer }
    }

    /// `show(Intc listener)`
    pub fn show(&self, listener: Rc<dyn Fn(i32)>) {
        *self.consumer.borrow_mut() = listener;
        self.dialog.show();
    }
}

impl Default for IconSelectDialog {
    fn default() -> Self {
        Self::new()
    }
}

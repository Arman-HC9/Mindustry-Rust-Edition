// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/CampaignCompleteDialog.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::interp;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::ElementExt;

use crate::core::ui::UI;
use crate::gen_::Icon;
use crate::type_::planet::Planet;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::paused_dialog::PausedDialog;

/// `CampaignCompleteDialog`
pub struct CampaignCompleteDialog {
    pub dialog: Rc<BaseDialog>,
}

impl CampaignCompleteDialog {
    /// `new CampaignCompleteDialog()`
    pub fn new() -> CampaignCompleteDialog {
        let dialog = BaseDialog::new("");

        dialog.add_close_listener();
        dialog.should_pause.set(true);

        dialog.buttons.defaults().size_wh(210.0, 64.0);
        {
            let dw = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@menu", Icon::left(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
                PausedDialog::run_exit_save();
            }));
        }

        {
            let dw = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@continue", Icon::ok(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }));
        }

        CampaignCompleteDialog { dialog }
    }

    /// `show(Planet planet)`
    pub fn show(&self, planet: &'static Planet) {
        let d = &self.dialog;
        d.cont.clear();

        d.cont.add_str(&Core::bundle().format("campaign.complete", &[format!("[#{}]{}[]", planet.icon_color.get(), planet.localized_name.borrow()).into()])).row();

        let playtime = planet.sectors.borrow().iter().map(|s| if s.has_save() { s.save.borrow().as_ref().and_then(|sv| sv.meta.borrow().as_ref().map(|m| m.time_played)).unwrap_or(0) as f32 } else { 0.0 }).sum::<f32>() / 1000.0;

        // TODO needs more info?
        d.cont.add_str(&Core::bundle().format("campaign.playtime", &[UI::format_time(playtime).into()])).left().row();

        d.set_translation(0.0, -(Core::graphics().get_height() as f32));
        let mut c = d.color();
        c.a = 0.0;
        d.set_color(&c);

        d.dialog.show_action(
            &Core::scene(),
            Some(Actions::sequence(vec![Actions::parallel(vec![
                Actions::fade_in_interp(1.1, Some(&interp::fade)),
                Actions::translate_by_interp(0.0, Core::graphics().get_height() as f32, 6.0, Some(&interp::pow5Out)),
            ])])),
        );
    }
}

impl Default for CampaignCompleteDialog {
    fn default() -> Self {
        Self::new()
    }
}

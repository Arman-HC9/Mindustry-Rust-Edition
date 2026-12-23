// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/CampaignRulesDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::layout::table::Table;

use crate::game::difficulty::Difficulty;
use crate::gen_::{Call, Tex};
use crate::type_::planet::Planet;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    planet: RefCell<Option<&'static Planet>>,
    current: RefCell<Option<Rc<Table>>>,
}

/// `CampaignRulesDialog`
pub struct CampaignRulesDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl CampaignRulesDialog {
    /// `new CampaignRulesDialog()`
    pub fn new() -> CampaignRulesDialog {
        let dialog = BaseDialog::new("@campaign.difficulty");
        let s = Rc::new(State { planet: RefCell::new(None), current: RefCell::new(None) });

        dialog.add_close_button();

        {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || {
                let Some(planet) = *s2.planet.borrow() else { return };
                planet.save_rules();

                let state = Vars::state();
                if state.is_game() && state.is_campaign() && state.get_planet().is_some_and(|p| std::ptr::eq(p, planet)) {
                    planet.campaign_rules.borrow().apply(planet, &mut Vars::state().rules);
                    Call::set_rules(Vars::state().rules.clone());
                }
            }));
        }

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            BaseDialog::on_resize(
                &(dialog.clone() as Rc<dyn arc_core::scene::element::Element>),
                Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        Self::rebuild(&d, &s2);
                    }
                }),
            );
        }

        CampaignRulesDialog { dialog, s }
    }

    fn rebuild(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        let planet = s.planet.borrow().expect("planet");
        dialog.cont.clear();

        let s2 = s.clone();
        dialog
            .cont
            .top()
            .pane_cons(move |inner| {
                inner.top().left().defaults().fill_x().left().pad(5.0);
                *s2.current.borrow_mut() = Some(inner.clone());

                inner
                    .table_background_cons(Some(Tex::button()), move |t| {
                        t.margin(10.0);
                        let group = ButtonGroup::<Button>::new();
                        let style = Styles::flat_togglet();

                        t.defaults().size_wh(140.0, 50.0);

                        for diff in Difficulty::all {
                            let diff = *diff;
                            t.button_style(&diff.localized(), style.clone(), Some(Rc::new(move || planet.campaign_rules.borrow_mut().difficulty = diff)))
                                .group(&group)
                                .checked_by(move |_| planet.campaign_rules.borrow().difficulty == diff)
                                .tooltip(&diff.info());

                            if Core::graphics().is_portrait() && diff as i32 % 2 == 1 {
                                t.row();
                            }
                        }
                    })
                    .left()
                    .fill_bool(false, false)
                    .expand_int(0, 0)
                    .row();

                let check = |text: &str, set: Rc<dyn Fn(bool)>, get: Rc<dyn Fn() -> bool>| Self::check(&s2, text, set, get);

                if planet.allow_sector_invasion.get() {
                    check("@rules.invasions", Rc::new(move |b| planet.campaign_rules.borrow_mut().sector_invasion = b), Rc::new(move || planet.campaign_rules.borrow().sector_invasion));
                }

                check("@rules.fog", Rc::new(move |b| planet.campaign_rules.borrow_mut().fog = b), Rc::new(move || planet.campaign_rules.borrow().fog));
                check("@rules.hidespawns", Rc::new(move |b| planet.campaign_rules.borrow_mut().hide_spawns = b), Rc::new(move || planet.campaign_rules.borrow().hide_spawns));
                check("@rules.randomwaveai", Rc::new(move |b| planet.campaign_rules.borrow_mut().random_wave_ai = b), Rc::new(move || planet.campaign_rules.borrow().random_wave_ai));
                check("@rules.pauseDisabled", Rc::new(move |b| planet.campaign_rules.borrow_mut().pause_disabled = b), Rc::new(move || planet.campaign_rules.borrow().pause_disabled));

                if planet.show_rts_ai_rule.get() {
                    check("@rules.rtsai.campaign", Rc::new(move |b| planet.campaign_rules.borrow_mut().rts_ai = b), Rc::new(move || planet.campaign_rules.borrow().rts_ai));
                }

                if !planet.clear_sector_on_lose.get() {
                    check("@rules.clearsectoronloss", Rc::new(move |b| planet.campaign_rules.borrow_mut().clear_sector_on_lose = b), Rc::new(move || planet.campaign_rules.borrow().clear_sector_on_lose));
                }
            })
            .grow_y();
    }

    /// `show(Planet planet)`
    pub fn show(&self, planet: &'static Planet) {
        *self.s.planet.borrow_mut() = Some(planet);

        Self::rebuild(&self.dialog, &self.s);
        self.dialog.show();
    }

    fn check(s: &Rc<State>, text: &str, cons: Rc<dyn Fn(bool)>, prov: Rc<dyn Fn() -> bool>) {
        let info_text = format!("{}.info", &text[1..]);
        let current = s.current.borrow().clone().expect("current");
        // (`condition` is always true)
        let cell = current.check(text, Some(cons)).checked(prov()).update(|a| a.set_disabled(false));
        if Core::bundle().has(&info_text) {
            cell.tooltip(&format!("{text}.info"));
        }
        cell.get().left();
        current.row();
    }
}

impl Default for CampaignRulesDialog {
    fn default() -> Self {
        Self::new()
    }
}

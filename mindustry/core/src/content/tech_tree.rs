// port of: Mindustry-160.8/core/src/mindustry/content/TechTree.java

//! Class for storing a list of TechNodes with some utility tree builder methods; context dependent.
//! Nodes are leaked (`&'static`): the tree lives as long as the program, `remove()` only unlinks.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::rt::global::Global;
use arc_core::struct_::object_float_map::ObjectFloatMap;
use arc_core::struct_::seq::Seq;

use crate::ctype::content::ContentT;
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::game::objectives::{Objective, Produce, Research, SectorComplete};
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::planet::Planet;
use crate::type_::sector_preset::SectorPreset;

struct TechTreeData {
    context: Option<&'static TechNode>,
    all: Vec<&'static TechNode>,
    roots: Vec<&'static TechNode>,
}

static DATA: Global<TechTreeData> = Global::lazy(|| TechTreeData { context: None, all: Vec::new(), roots: Vec::new() });

pub struct TechTree;

impl TechTree {
    /// `all`
    pub fn all() -> Vec<&'static TechNode> {
        DATA.get().all.clone()
    }

    /// `roots`
    pub fn roots() -> Vec<&'static TechNode> {
        DATA.get().roots.clone()
    }

    /// `roots.add(node)`
    pub fn add_root(node: &'static TechNode) {
        DATA.get().roots.push(node);
    }

    /// `nodeRoot(String name, UnlockableContent content, Runnable children)`
    pub fn node_root(name: &str, content: &'static dyn UnlockableT, children: impl FnOnce()) -> &'static TechNode {
        Self::node_root_unlock(name, content, false, children)
    }

    /// `nodeRoot(String name, UnlockableContent content, boolean requireUnlock, Runnable children)`
    pub fn node_root_unlock(name: &str, content: &'static dyn UnlockableT, require_unlock: bool, children: impl FnOnce()) -> &'static TechNode {
        let root = Self::node_req(content, content.research_requirements(), children);
        *root.name.borrow_mut() = Some(name.to_string());
        root.requires_unlock.set(require_unlock);
        DATA.get().roots.push(root);
        root
    }

    /// `node(UnlockableContent content, Runnable children)`
    pub fn node(content: &'static dyn UnlockableT, children: impl FnOnce()) -> &'static TechNode {
        Self::node_req(content, content.research_requirements(), children)
    }

    /// `node(UnlockableContent content, ItemStack[] requirements, Runnable children)`
    pub fn node_req(content: &'static dyn UnlockableT, requirements: Vec<ItemStack>, children: impl FnOnce()) -> &'static TechNode {
        Self::node_req_obj(content, requirements, None, children)
    }

    /// `node(UnlockableContent content, ItemStack[] requirements, Seq<Objective> objectives, Runnable children)`
    pub fn node_req_obj(
        content: &'static dyn UnlockableT,
        requirements: Vec<ItemStack>,
        objectives: Option<Seq<Rc<dyn Objective>>>,
        children: impl FnOnce(),
    ) -> &'static TechNode {
        let context = DATA.get().context;
        let node = TechNode::new(context, content, requirements);
        if let Some(objectives) = objectives {
            node.objectives.borrow_mut().add_all(&objectives);
        }

        // insert missing sector parent dependencies
        if let Some(ctx) = context {
            if let Some(preset) = (ctx.content as &'static dyn ContentT).find_class::<SectorPreset>() {
                let has = node.objectives.borrow().iter().any(|o| o.as_sector_complete().is_some_and(|sc| std::ptr::eq(sc.preset, preset)));
                if !has {
                    node.objectives.borrow_mut().insert(0, Rc::new(SectorComplete::new(preset)));
                }
            }
        }

        let prev = DATA.get().context;
        DATA.get().context = Some(node);
        children();
        DATA.get().context = prev;

        node
    }

    /// `node(UnlockableContent content, Seq<Objective> objectives, Runnable children)`
    pub fn node_obj(content: &'static dyn UnlockableT, objectives: Seq<Rc<dyn Objective>>, children: impl FnOnce()) -> &'static TechNode {
        Self::node_req_obj(content, content.research_requirements(), Some(objectives), children)
    }

    /// `node(UnlockableContent block)`
    pub fn node_leaf(block: &'static dyn UnlockableT) -> &'static TechNode {
        Self::node(block, || {})
    }

    /// `nodeProduce(UnlockableContent content, Seq<Objective> objectives, Runnable children)`
    pub fn node_produce_obj(content: &'static dyn UnlockableT, mut objectives: Seq<Rc<dyn Objective>>, children: impl FnOnce()) -> &'static TechNode {
        objectives.add(Rc::new(Produce::new(content)));
        Self::node_req_obj(content, content.research_requirements(), Some(objectives), children)
    }

    /// `nodeProduce(UnlockableContent content, Runnable children)`
    pub fn node_produce(content: &'static dyn UnlockableT, children: impl FnOnce()) -> &'static TechNode {
        Self::node_produce_obj(content, Seq::new(), children)
    }

    /// `context()`
    pub fn context() -> Option<&'static TechNode> {
        DATA.get().context
    }
}

pub struct TechNode {
    /// Depth in tech tree.
    pub depth: Cell<i32>,
    /// Name for root node - used in tech tree selector.
    pub name: RefCell<Option<String>>,
    /// For roots only. If true, this needs to be unlocked before it is selectable in the research dialog. Does not apply
    /// when you are on the planet itself.
    pub requires_unlock: Cell<bool>,
    /// Requirement node.
    pub parent: Cell<Option<&'static TechNode>>,
    pub root_node: Option<&'static TechNode>,
    /// Multipliers for research costs on a per-item basis. Inherits from parent.
    pub research_cost_multipliers: RefCell<Rc<RefCell<ObjectFloatMap<&'static Item>>>>,
    /// Content to be researched.
    pub content: &'static dyn UnlockableT,
    /// Item requirements for this content.
    pub requirements: RefCell<Vec<ItemStack>>,
    /// Requirements that have been fulfilled. Always the same length as the requirement array.
    pub finished_requirements: RefCell<Vec<ItemStack>>,
    /// Extra objectives needed to research this.
    pub objectives: RefCell<Seq<Rc<dyn Objective>>>,
    /// Nodes that depend on this node.
    pub children: RefCell<Vec<&'static TechNode>>,
    /// Planet associated with this tech node. Null to auto-detect, or use Serpulo if no associated planet is found.
    pub planet: Cell<Option<&'static Planet>>,
    /// `icon`: custom icon of the node (roots), null to use the content icon
    pub icon: RefCell<Option<arc_core::scene::style::drawable::DrawableRef>>,
}

impl TechNode {
    /// `icon()`
    pub fn icon(&self) -> arc_core::scene::style::drawable::DrawableRef {
        match self.icon.borrow().clone() {
            Some(i) => i,
            None => Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&self.content.ui_icon.borrow().clone().expect("uiIcon"))),
        }
    }

    /// `TechNode(TechNode parent, UnlockableContent content, ItemStack[] requirements)`
    pub fn new(parent: Option<&'static TechNode>, content: &'static dyn UnlockableT, requirements: Vec<ItemStack>) -> &'static TechNode {
        let (root_node, planet, multipliers) = match parent {
            Some(p) => (Some(p.root_node.unwrap_or(p)), p.planet.get(), p.research_cost_multipliers.borrow().clone()),
            None => (None, None, Rc::new(RefCell::new(ObjectFloatMap::new()))),
        };

        let mut requirements = requirements;
        if multipliers.borrow().size() > 0 {
            requirements = ItemStack::copy_all(&requirements);
            for requirement in requirements.iter_mut() {
                requirement.amount = (requirement.amount as f32 * multipliers.borrow().get_or(&requirement.item, 1.0)) as i32;
            }
        }

        let node: &'static TechNode = Box::leak(Box::new(TechNode {
            depth: Cell::new(parent.map_or(0, |p| p.depth.get() + 1)),
            name: RefCell::new(None),
            requires_unlock: Cell::new(false),
            parent: Cell::new(parent),
            root_node,
            research_cost_multipliers: RefCell::new(multipliers),
            content,
            requirements: RefCell::new(Vec::new()),
            finished_requirements: RefCell::new(Vec::new()),
            objectives: RefCell::new(Seq::new()),
            children: RefCell::new(Vec::new()),
            planet: Cell::new(planet),
            icon: RefCell::new(None),
        }));
        if let Some(p) = parent {
            p.children.borrow_mut().push(node);
        }

        node.setup_requirements(requirements);

        let mut used: Vec<&'static dyn UnlockableT> = Vec::new();

        // add dependencies as objectives.
        content.get_dependencies(&mut |d| {
            if !used.iter().any(|u| crate::ctype::content::same(*u, d)) {
                used.push(d);
                node.objectives.borrow_mut().add(Rc::new(Research::new(d)));
            }
        });

        content.unlockable_part().tech_node.set(Some(node));
        content.unlockable_part().tech_nodes.borrow_mut().push(node);
        DATA.get().all.push(node);
        node
    }

    /// Recursively iterates through everything that is a child of this node. Includes itself.
    pub fn each(&'static self, consumer: &mut dyn FnMut(&'static TechNode)) {
        consumer(self);
        let children = self.children.borrow().clone();
        for child in children {
            child.each(consumer);
        }
    }

    /// Adds the specified database tab to all the content in this tree.
    pub fn add_database_tab(&'static self, tab: &'static dyn UnlockableT) {
        self.each(&mut |node| crate::ctype::unlockable_content::add_database_tab(node.content.unlockable_part(), tab));
    }

    /// Adds the specified planet to the shownPlanets of all the content in this tree.
    pub fn add_planet(&'static self, planet: &'static Planet) {
        self.each(&mut |node| {
            let mut shown = node.content.unlockable_part().shown_planets.borrow_mut();
            if !shown.iter().any(|p| std::ptr::eq(*p, planet)) {
                shown.push(planet);
            }
        });
    }

    /// `localizedName()`
    pub fn localized_name(&self) -> String {
        let name = self.name.borrow().clone().unwrap_or_default();
        Core::bundle().get_or(&format!("techtree.{name}"), &name)
    }

    /// `setupRequirements(ItemStack[] requirements)`
    pub fn setup_requirements(&self, requirements: Vec<ItemStack>) {
        let mut finished = Vec::with_capacity(requirements.len());

        // load up the requirements that have been finished if settings are available
        for r in requirements.iter() {
            let amount = if Core::has_settings() {
                Core::settings().get_int_or(&format!("req-{}-{}", self.content.unlockable_part().name, r.item.name), 0)
            } else {
                0
            };
            finished.push(ItemStack::new(r.item, amount));
        }
        *self.requirements.borrow_mut() = requirements;
        *self.finished_requirements.borrow_mut() = finished;
    }

    /// Resets finished requirements and saves.
    pub fn reset(&self) {
        for stack in self.finished_requirements.borrow_mut().iter_mut() {
            stack.amount = 0;
        }
        self.save();
    }

    /// Removes this node from the tech tree.
    pub fn remove(&'static self) {
        DATA.get().all.retain(|n| !std::ptr::eq(*n, self));
        if let Some(p) = self.parent.get() {
            p.children.borrow_mut().retain(|n| !std::ptr::eq(*n, self));
        }
    }

    /// Flushes research progress to settings.
    pub fn save(&self) {
        // save finished requirements by item type
        for stack in self.finished_requirements.borrow().iter() {
            let key = format!("req-{}-{}", self.content.unlockable_part().name, stack.item.name);
            // don't write a bunch of zeroes to the settings
            if Core::settings().get_int_or(&key, 0) != stack.amount {
                Core::settings().put_int(&key, stack.amount);
            }
        }
    }
}

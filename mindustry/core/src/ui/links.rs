// port of: Mindustry-160.8/core/src/mindustry/ui/Links.java

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::rt::global::Global;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::util::strings::Strings;

use crate::gen_::Icon;
use crate::graphics::pal::Pal;

static LINKS: Global<Option<Vec<std::rc::Rc<LinkEntry>>>> = Global::lazy(|| None);

/// `Links.LinkEntry`
pub struct LinkEntry {
    pub name: String,
    pub title: String,
    pub description: String,
    pub link: String,
    pub color: Color,
    pub icon: DrawableRef,
}

impl LinkEntry {
    /// `LinkEntry(String name, String link, Drawable icon, Color color)`
    pub fn new(name: &str, link: &str, icon: DrawableRef, color: Color) -> LinkEntry {
        LinkEntry {
            name: name.to_string(),
            color,
            description: Core::bundle().get_or(&format!("link.{name}.description"), ""),
            link: link.to_string(),
            icon,
            title: Core::bundle().get_or(&format!("link.{name}.title"), &Strings::capitalize(&name.replace('-', " "))),
        }
    }
}

/// `Links`
pub struct Links;

impl Links {
    /// `createLinks()`
    fn create_links() {
        let v = |s: &str| Color::value_of(s);
        let e = |n: &str, l: &str, i: DrawableRef, c: Color| std::rc::Rc::new(LinkEntry::new(n, l, i, c));
        *LINKS.get() = Some(vec![
            e("discord", "https://discord.gg/mindustry", Icon::discord(), v("7289da")),
            e("changelog", "https://github.com/Anuken/Mindustry/releases", Icon::list(), Pal::accent.cpy()),
            e("trello", "https://trello.com/b/aE2tcUwF", Icon::trello(), v("026aa7")),
            e("wiki", "https://mindustrygame.github.io/wiki/", Icon::book(), v("0f142f")),
            e("suggestions", "https://github.com/Anuken/Mindustry-Suggestions/issues/new/choose/", Icon::add(), v("ebebeb")),
            e("reddit", "https://www.reddit.com/r/Mindustry/", Icon::redditAlien(), v("ee593b")),
            e("itch.io", "https://anuke.itch.io/mindustry", Icon::itchio(), v("fa5c5c")),
            e("google-play", "https://play.google.com/store/apps/details?id=io.anuke.mindustry", Icon::googleplay(), v("689f38")),
            e("f-droid", "https://f-droid.org/packages/io.anuke.mindustry/", Icon::android(), v("026aa7")),
            e("github", "https://github.com/Anuken/Mindustry/", Icon::github(), v("24292e")),
            e("dev-builds", "https://github.com/Anuken/MindustryBuilds", Icon::githubSquare(), v("fafbfc")),
            e("bug", "https://github.com/Anuken/Mindustry/issues/new?assignees=&labels=bug&projects=&template=bug_report.yml", Icon::wrench(), v("cbd97f")),
        ]);
    }

    /// `getLinks()`
    pub fn get_links() -> Vec<std::rc::Rc<LinkEntry>> {
        if LINKS.get().is_none() {
            Self::create_links();
        }
        LINKS.get().clone().unwrap()
    }
}

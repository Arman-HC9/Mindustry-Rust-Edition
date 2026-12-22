// port of: Mindustry-160.8/core/src/mindustry/ctype/Content.java


//! Base class for a content type that is loaded in `mindustry.core.ContentLoader`.
//!
//! Port notes (PORTING.md, core conventions): content is leaked (`&'static`). A class is a struct that embeds its
//! superclass (`Deref` to it) and implements [`ContentT`] with [`impl_content!`]; the methods subclasses override go
//! through the class table [`ContentVt`] (`const VT: ContentVt = ContentVt { init: Self::init, ..Parent::VT }`), whose
//! functions receive the outer object (`this: &dyn ContentT`) and find their class data with `this.find_class::<T>()`.
//! Construction has two steps like `arc.scene`: `new_part()` builds the fields, the object is leaked, then
//! `init(this)` runs the constructor bodies (registration in the content loader needs `getContentType()`, a virtual
//! call). Content identity is the address of its [`Content`] part ([`same`]).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;

use arc_core::files::fi::Fi;
use arc_core::rt::throwable::Throwable;

use crate::ctype::content_type::ContentType;
use crate::ctype::mappable_content::MappableContent;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableT};
use crate::vars::Vars;

/// The class table of `Content` and its subclasses: the methods subclasses override.
pub struct ContentVt {
    /// `getClass().getName()`
    pub class_name: &'static str,
    /// Returns the type name of this piece of content.
    /// This should return the same value for all instances of this content type.
    pub get_content_type: fn(&dyn ContentT) -> ContentType,
    /// Called when this content is removed in a data patch.
    pub remove_content: fn(&dyn ContentT),
    /// Called after all content and modules are created. Do not use to load regions or texture data!
    pub init: fn(&dyn ContentT),
    /// Called after init().
    pub post_init: fn(&dyn ContentT),
    /// Called after being patched.
    pub after_patch: fn(&dyn ContentT),
    /// Called after all content is created, only on non-headless versions.
    /// Use for loading regions or other image data.
    pub load: fn(&dyn ContentT),
    /// Called right before load().
    pub load_icon: fn(&dyn ContentT),
    /// @return whether an error occurred during mod loading.
    pub has_errored: fn(&dyn ContentT) -> bool,
    /// `toString()`
    pub to_string: fn(&dyn ContentT) -> String,

    //UnlockableContent
    pub is_banned: fn(&dyn ContentT) -> bool,
    /// Initializes stats on demand. Called every time the block stats are shown.
    pub set_stats: fn(&dyn ContentT),
    /// Iterates through any implicit dependencies of this content.
    /// For blocks, this would be the items required to build it.
    pub get_dependencies: fn(&dyn ContentT, &mut dyn FnMut(&'static dyn UnlockableT)),
    /// Called when this content is unlocked. Use this to unlock other related content.
    pub on_unlock: fn(&dyn ContentT),
    /// Whether this content is always hidden in the content database dialog.
    pub is_hidden: fn(&dyn ContentT) -> bool,
    /// @return whether to show a notification toast when this is unlocked
    pub show_unlock: fn(&dyn ContentT) -> bool,
    pub logic_visible: fn(&dyn ContentT) -> bool,
    /// Display any extra info after details.
    pub display_extra: fn(&dyn ContentT, &std::rc::Rc<arc_core::scene::ui::layout::table::Table>),
    /// @return items needed to research this content
    pub research_requirements: fn(&dyn ContentT) -> Vec<crate::type_::item_stack::ItemStack>,
    /// `createIcons(MultiPacker packer)`: generates the derived sprites (outlines, edges...) of this content.
    pub create_icons: fn(&dyn ContentT, &mut crate::graphics::multi_packer::MultiPacker),
}

/// A content object of any class.
pub trait ContentT: Any {
    /// The `Content` part.
    fn content(&self) -> &Content;
    /// The embedded superclass part, `None` for `Content` itself.
    fn super_(&self) -> Option<&dyn ContentT>;
    /// The class table.
    fn vt(&self) -> &'static ContentVt;
    fn as_any(&self) -> &dyn Any;
    fn as_dyn(&self) -> &dyn ContentT;

    /// `this instanceof MappableContent`
    fn as_mappable(&self) -> Option<&MappableContent> {
        self.as_dyn().find_class::<MappableContent>()
    }

    /// `this instanceof UnlockableContent`
    fn as_unlockable(&self) -> Option<&dyn UnlockableT> {
        None
    }
}

impl dyn ContentT {
    /// The `T` part of this object (Java cast to a superclass), walking the embedded superclass parts.
    pub fn find_class<T: Any>(&self) -> Option<&T> {
        // (from the whole object, even if this is only the superclass part of it: they are the same object in Java)
        let mut cur: &dyn ContentT = match self.content().self_ref.get() {
            Some(whole) => whole,
            None => self,
        };
        loop {
            if let Some(t) = cur.as_any().downcast_ref::<T>() {
                return Some(t);
            }
            cur = cur.super_()?;
        }
    }

    /// `instanceof T`
    pub fn is<T: Any>(&self) -> bool {
        self.find_class::<T>().is_some()
    }

    /// `this` as a leaked reference (content is never freed).
    pub fn this(&self) -> &'static dyn ContentT {
        self.content().self_ref.get().unwrap_or_else(|| panic!("content used before its constructor ran"))
    }
}

impl std::ops::Deref for dyn ContentT {
    type Target = Content;

    fn deref(&self) -> &Content {
        self.content()
    }
}

impl fmt::Display for dyn ContentT {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_())
    }
}

impl fmt::Debug for dyn ContentT {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_())
    }
}

/// Java `a == b` for content.
pub fn same(a: &dyn ContentT, b: &dyn ContentT) -> bool {
    std::ptr::eq(a.content(), b.content())
}

/// Java `a == b` for nullable content.
pub fn same_opt(a: Option<&dyn ContentT>, b: Option<&dyn ContentT>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => same(a, b),
        _ => false,
    }
}

/// Implements [`ContentT`] for a class that embeds its superclass in `$field` (`self` for `Content` itself).
#[macro_export]
macro_rules! impl_content {
    ($ty:ty, $field:ident, $vt:expr) => {
        impl $crate::ctype::content::ContentT for $ty {
            fn content(&self) -> &$crate::ctype::content::Content {
                $crate::ctype::content::ContentT::content(&self.$field)
            }

            fn super_(&self) -> Option<&dyn $crate::ctype::content::ContentT> {
                Some(&self.$field)
            }

            fn vt(&self) -> &'static $crate::ctype::content::ContentVt {
                &$vt
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn as_dyn(&self) -> &dyn $crate::ctype::content::ContentT {
                self
            }
        }
    };
    //a subclass of UnlockableContent
    ($ty:ty, $field:ident, $vt:expr, unlockable) => {
        impl $crate::ctype::content::ContentT for $ty {
            fn content(&self) -> &$crate::ctype::content::Content {
                $crate::ctype::content::ContentT::content(&self.$field)
            }

            fn super_(&self) -> Option<&dyn $crate::ctype::content::ContentT> {
                Some(&self.$field)
            }

            fn vt(&self) -> &'static $crate::ctype::content::ContentVt {
                &$vt
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn as_dyn(&self) -> &dyn $crate::ctype::content::ContentT {
                self
            }

            fn as_unlockable(&self) -> Option<&dyn $crate::ctype::unlockable_content::UnlockableT> {
                Some(self)
            }
        }

        impl $crate::ctype::unlockable_content::UnlockableT for $ty {
            fn unlockable(&self) -> &$crate::ctype::unlockable_content::UnlockableContent {
                (self as &dyn $crate::ctype::content::ContentT)
                    .find_class::<$crate::ctype::unlockable_content::UnlockableContent>()
                    .unwrap()
            }
        }
    };
}

/// Leaks a new content object (content lives until the end, like Java content that the loader keeps forever).
pub fn leak<T: ContentT>(content: T) -> &'static T {
    Box::leak(Box::new(content))
}

#[derive(Clone)]
pub struct Content {
    pub id: Cell<i16>,
    /// Info on which mod this content was loaded from.
    /// shared by clones (`Object.clone()` copies the reference)
    pub minfo: std::rc::Rc<RefCell<ModContentInfo>>,
    /// If true, this content is invalid (added in a data patch and then removed).
    pub removed: Cell<bool>,
    /// The outer object (set by the constructor).
    pub(crate) self_ref: Cell<Option<&'static dyn ContentT>>,
}

impl ContentT for Content {
    fn content(&self) -> &Content {
        self
    }

    fn super_(&self) -> Option<&dyn ContentT> {
        None
    }

    fn vt(&self) -> &'static ContentVt {
        &Content::VT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_dyn(&self) -> &dyn ContentT {
        self
    }
}

impl Content {
    /// `Content` is abstract: the root table. `getContentType()` must be overridden; the UnlockableContent entries
    /// are its implementations (only reached through unlockable content).
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.ctype.Content",
        get_content_type: |_| panic!("AbstractMethodError: getContentType"),
        remove_content: Content::remove_content,
        init: |_| {},
        post_init: |_| {},
        after_patch: |_| {},
        load: |_| {},
        load_icon: |_| {},
        has_errored: Content::has_errored,
        to_string: Content::to_string,
        is_banned: UnlockableContent::is_banned,
        set_stats: UnlockableContent::set_stats,
        get_dependencies: UnlockableContent::get_dependencies,
        on_unlock: UnlockableContent::on_unlock,
        is_hidden: UnlockableContent::is_hidden,
        show_unlock: UnlockableContent::show_unlock,
        logic_visible: UnlockableContent::logic_visible,
        display_extra: UnlockableContent::display_extra,
        research_requirements: UnlockableContent::research_requirements,
        create_icons: |_, _| {},
    };

    /// The fields, before the constructor body runs.
    pub fn new_part() -> Content {
        Content { id: Cell::new(0), minfo: std::rc::Rc::new(RefCell::new(ModContentInfo::default())), removed: Cell::new(false), self_ref: Cell::new(None) }
    }

    /// The constructor body: `id = content.getBy(getContentType()).size; content.handleContent(this)`.
    pub fn init(this: &'static dyn ContentT) {
        this.content().self_ref.set(Some(this));
        let content = Vars::content();
        this.content().id.set(content.get_by(this.get_content_type()).len() as i16);
        content.handle_content(this);
    }

    /// Called when this content is removed in a data patch.
    fn remove_content(_this: &dyn ContentT) {}

    fn has_errored(this: &dyn ContentT) -> bool {
        this.minfo.borrow().error.is_some()
    }

    fn to_string(this: &dyn ContentT) -> String {
        format!("{}#{}", this.get_content_type().name(), this.id.get())
    }
}

/// The Java methods of `Content` (virtual ones dispatch through the class table).
pub trait ContentExt {
    fn get_content_type(&self) -> ContentType;
    fn remove_content(&self);
    fn init(&self);
    fn post_init(&self);
    fn after_patch(&self);
    fn load(&self);
    fn load_icon(&self);
    fn has_errored(&self) -> bool;
    /// `toString()`
    fn to_string_(&self) -> String;
    /// @return whether this is content from the base game.
    fn is_vanilla(&self) -> bool;
    /// @return whether this content is from a mod.
    fn is_modded(&self) -> bool;
    /// `compareTo(Content c)`
    fn compare_to(&self, c: &dyn ContentT) -> i32;
}

impl<T: ContentT + ?Sized> ContentExt for T {
    fn get_content_type(&self) -> ContentType {
        (self.vt().get_content_type)(self.as_dyn())
    }

    fn remove_content(&self) {
        (self.vt().remove_content)(self.as_dyn())
    }

    fn init(&self) {
        (self.vt().init)(self.as_dyn())
    }

    fn post_init(&self) {
        (self.vt().post_init)(self.as_dyn())
    }

    fn after_patch(&self) {
        (self.vt().after_patch)(self.as_dyn())
    }

    fn load(&self) {
        (self.vt().load)(self.as_dyn())
    }

    fn load_icon(&self) {
        (self.vt().load_icon)(self.as_dyn())
    }

    fn has_errored(&self) -> bool {
        (self.vt().has_errored)(self.as_dyn())
    }

    fn to_string_(&self) -> String {
        (self.vt().to_string)(self.as_dyn())
    }

    fn is_vanilla(&self) -> bool {
        self.content().minfo.borrow().mod_.is_none()
    }

    fn is_modded(&self) -> bool {
        !self.is_vanilla()
    }

    fn compare_to(&self, c: &dyn ContentT) -> i32 {
        let (a, b) = (self.content().id.get(), c.content().id.get());
        if a < b {
            -1
        } else if a == b {
            0
        } else {
            1
        }
    }
}

/// `ModContentInfo`
#[derive(Default)]
pub struct ModContentInfo {
    /// The mod that loaded this piece of content .
    pub mod_: Option<std::rc::Rc<crate::mod_::mods::LoadedMod>>,
    /// File that this content was loaded from.
    pub source_file: Option<Fi>,
    /// The error that occurred during loading, if applicable. Null if no error occurred.
    pub error: Option<String>,
    /// Base throwable that caused the error.
    pub base_error: Option<Throwable>,
    /// The data patcher asset (`ContentAsset`) this content was loaded from, if any.
    pub asset: Option<crate::mod_::data::data_asset::DataAssetRef>,
}

/// Java `public static T name;` fields of the content lists (`Items.copper`), assigned by their `load()`: each field
/// has a getter (a NullPointerException before `load()`), a nullable getter and a setter.
///
/// ```ignore
/// content_statics! { Items { copper copper_opt set_copper: &'static Item, ... } }
/// ```
#[macro_export]
macro_rules! content_statics {
    ($holder:ident { $($name:ident $opt:ident $set:ident : $ty:ty),* $(,)? }) => {
        const _: () = {
            #[allow(non_snake_case)]
            #[derive(Default)]
            struct __Fields {
                $($name: Option<$ty>,)*
            }

            static __FIELDS: arc_core::rt::global::Global<__Fields> = arc_core::rt::global::Global::lazy(__Fields::default);

            #[allow(non_snake_case, dead_code)]
            impl $holder {
                $(
                    pub fn $name() -> $ty {
                        __FIELDS.get().$name.unwrap_or_else(|| {
                            panic!("NullPointerException: {}.{} is null", stringify!($holder), stringify!($name))
                        })
                    }

                    pub fn $opt() -> Option<$ty> {
                        __FIELDS.get().$name
                    }

                    pub fn $set(value: $ty) {
                        __FIELDS.get().$name = Some(value);
                    }
                )*
            }
        };
    };
}

/// `mindustry.ctype.Content` for reflection.
pub static CONTENT_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.ctype.Content", Some(&arc_core::rt::reflect::OBJECT));
/// `mindustry.ctype.MappableContent` for reflection.
pub static MAPPABLE_CONTENT_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.ctype.MappableContent", Some(&CONTENT_CLASS));
/// `mindustry.ctype.UnlockableContent` for reflection.
pub static UNLOCKABLE_CONTENT_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.ctype.UnlockableContent", Some(&MAPPABLE_CONTENT_CLASS));

/// A content object seen as a reflection value (`Value::Obj`): its Java class and the content. Equality and hash are
/// identity, like `Content` in Java.
pub struct ContentRef {
    pub class: &'static arc_core::rt::reflect::Class,
    pub content: &'static dyn ContentT,
}

impl arc_core::rt::reflect::Reflect for ContentRef {
    fn get_class(&self) -> &'static arc_core::rt::reflect::Class {
        self.class
    }

    fn java_hash_code(&self) -> i32 {
        self.content as *const dyn ContentT as *const u8 as usize as i32
    }

    fn java_equals(&self, other: &dyn arc_core::rt::reflect::Reflect) -> bool {
        other.downcast_ref::<ContentRef>().is_some_and(|o| std::ptr::addr_eq(o.content as *const dyn ContentT, self.content as *const dyn ContentT))
    }

    fn java_to_string(&self) -> String {
        match self.content.as_mappable() {
            Some(m) => m.name.clone(),
            None => format!("{}@{:x}", self.class.name, self.java_hash_code()),
        }
    }
}

impl ContentRef {
    /// The content of a value made by `content_value!`.
    pub fn get(v: &arc_core::rt::reflect::Value) -> &'static dyn ContentT {
        match v {
            arc_core::rt::reflect::Value::Obj(o) => {
                o.borrow().downcast_ref::<ContentRef>().expect("ClassCastException: not a content").content
            }
            _ => panic!("IllegalArgumentException: expected a content, got {v:?}"),
        }
    }
}

/// `ClassOf`/`HasClass`/`ToValue`/`FromValue` for `&'static T` (a content class) through [`ContentRef`].
#[macro_export]
macro_rules! content_value {
    ($t:ty, $class:expr) => {
        impl arc_core::rt::reflect::ClassOf for &'static $t {
            const CLASS: &'static arc_core::rt::reflect::Class = $class;
        }
        impl arc_core::rt::reflect::HasClass for &'static $t {
            fn class() -> &'static arc_core::rt::reflect::Class {
                $class
            }
        }
        impl arc_core::rt::reflect::ToValue for &'static $t {
            fn to_value(&self) -> arc_core::rt::reflect::Value {
                arc_core::rt::reflect::Value::obj($crate::ctype::content::ContentRef { class: $class, content: *self })
            }
        }
        impl arc_core::rt::reflect::FromValue for &'static $t {
            fn from_value(v: &arc_core::rt::reflect::Value) -> Self {
                $crate::ctype::content::ContentRef::get(v).find_class::<$t>().expect("ClassCastException")
            }
        }
    };
}

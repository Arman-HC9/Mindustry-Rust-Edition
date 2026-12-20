// port of: Mindustry-160.8/core/src/mindustry/ui/builder/UiStyleLookup.java

use std::rc::Rc;

use arc_core::scene::ui::button::ButtonStyle;
use arc_core::scene::ui::check_box::CheckBoxStyle;
use arc_core::scene::ui::dialog::DialogStyle;
use arc_core::scene::ui::image_button::ImageButtonStyle;
use arc_core::scene::ui::label::LabelStyle;
use arc_core::scene::ui::scroll_pane::ScrollPaneStyle;
use arc_core::scene::ui::slider::SliderStyle;
use arc_core::scene::ui::text_button::TextButtonStyle;
use arc_core::scene::ui::text_field::TextFieldStyle;
use arc_core::scene::ui::tree_element::TreeStyle;

use crate::ui::styles::Styles;

/// A style class that `UiStyleLookup::get` can search (Java keys its map by the exact declared field type, `Class<?>`).
pub trait StyleClass: Sized {
    /// The `Styles` field of this exact type called `name`.
    fn lookup(name: &str) -> Option<Rc<Self>>;
}

impl StyleClass for ButtonStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultb" => Styles::defaultb(),
            "underlineb" => Styles::underlineb(),
            _ => return None,
        })
    }
}

impl StyleClass for TextButtonStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultt" => Styles::defaultt(),
            "flatt" => Styles::flatt(),
            "grayt" => Styles::grayt(),
            "flatTogglet" => Styles::flat_togglet(),
            "flatBordert" => Styles::flat_bordert(),
            "nonet" => Styles::nonet(),
            "logicTogglet" => Styles::logic_togglet(),
            "flatToggleMenut" => Styles::flat_toggle_menut(),
            "togglet" => Styles::togglet(),
            "cleart" => Styles::cleart(),
            "clearTogglet" => Styles::clear_togglet(),
            "fullTogglet" => Styles::full_togglet(),
            "squareTogglet" => Styles::square_togglet(),
            "logict" => Styles::logict(),
            _ => return None,
        })
    }
}

impl StyleClass for ImageButtonStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaulti" => Styles::defaulti(),
            "nodei" => Styles::nodei(),
            "emptyi" => Styles::emptyi(),
            "emptyTogglei" => Styles::empty_togglei(),
            "selecti" => Styles::selecti(),
            "logici" => Styles::logici(),
            "geni" => Styles::geni(),
            "grayi" => Styles::grayi(),
            "graySquarei" => Styles::gray_squarei(),
            "flati" => Styles::flati(),
            "squarei" => Styles::squarei(),
            "squareTogglei" => Styles::square_togglei(),
            "grayTogglei" => Styles::gray_togglei(),
            "clearNonei" => Styles::clear_nonei(),
            "cleari" => Styles::cleari(),
            "clearTogglei" => Styles::clear_togglei(),
            "clearNoneTogglei" => Styles::clear_none_togglei(),
            _ => return None,
        })
    }
}

impl StyleClass for ScrollPaneStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultPane" => Styles::default_pane(),
            "horizontalPane" => Styles::horizontal_pane(),
            "smallPane" => Styles::small_pane(),
            "noBarPane" => Styles::no_bar_pane(),
            _ => return None,
        })
    }
}

impl StyleClass for SliderStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultSlider" => Styles::default_slider(),
            _ => return None,
        })
    }
}

impl StyleClass for LabelStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultLabel" => Styles::default_label(),
            "outlineLabel" => Styles::outline_label(),
            "techLabel" => Styles::tech_label(),
            "monoLabel" => Styles::mono_label(),
            _ => return None,
        })
    }
}

impl StyleClass for TextFieldStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultField" => Styles::default_field(),
            "nodeField" => Styles::node_field(),
            "areaField" => Styles::area_field(),
            "nodeArea" => Styles::node_area(),
            _ => return None,
        })
    }
}

impl StyleClass for CheckBoxStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultCheck" => Styles::default_check(),
            _ => return None,
        })
    }
}

impl StyleClass for DialogStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultDialog" => Styles::default_dialog(),
            "fullDialog" => Styles::full_dialog(),
            _ => return None,
        })
    }
}

impl StyleClass for TreeStyle {
    fn lookup(name: &str) -> Option<Rc<Self>> {
        Some(match name {
            "defaultTree" => Styles::default_tree(),
            _ => return None,
        })
    }
}

/// Grabs style fields by name from {@link Styles}.
pub struct UiStyleLookup;

impl UiStyleLookup {
    /// `get(Class<T> type, String name)`
    pub fn get<T: StyleClass>(name: &str) -> Option<Rc<T>> {
        T::lookup(name)
    }
}

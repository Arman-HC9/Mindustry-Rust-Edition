// port of: Mindustry-160.8/core/src/mindustry/ui/MobileButton.java

use std::rc::Rc;

use arc_core::graphics::g2d::batch::Runnable;
use arc_core::scene::element::{new_element, ElementExt, ElementVt};
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::util::align::Align;

/// `MobileButton`
pub struct MobileButton {
    pub image_button: ImageButton,
}

impl MobileButton {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.MobileButton", ..ImageButton::VT };

    /// `new MobileButton(Drawable icon, String text, Runnable listener)`
    pub fn new(icon: DrawableRef, text: &str, listener: Runnable) -> Rc<MobileButton> {
        let b = new_element(MobileButton { image_button: ImageButton::new_part() });
        ImageButton::init(&*b, arc_core::core::Core::scene().get_style::<arc_core::scene::ui::image_button::ImageButtonStyle>());
        let image = arc_core::scene::ui::image::Image::new_drawable(Some(icon));
        b.replace_image(image);
        b.clicked(listener);
        b.row();
        b.add_str(text).grow_x().wrap().center().get().set_alignment2(Align::center, Align::center);
        b
    }
}

arc_core::impl_element!(MobileButton, image_button, MobileButton::VT);

impl std::ops::Deref for MobileButton {
    type Target = ImageButton;

    fn deref(&self) -> &ImageButton {
        &self.image_button
    }
}

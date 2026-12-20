// port of: Mindustry-160.8/core/src/mindustry/editor/data/AssetView.java

use std::rc::Rc;

use arc_core::scene::ui::layout::table::Table;

use crate::editor::data::map_assets_dialog::MapAssetsDialog;

/// `AssetView`
pub trait AssetView {
    fn build(&self, diag: &Rc<MapAssetsDialog>, table: &Rc<Table>);
    fn build_buttons(&self, diag: &Rc<MapAssetsDialog>, buttons: &Rc<Table>);
}

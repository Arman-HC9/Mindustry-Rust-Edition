// port of: Mindustry-160.8/core/src/mindustry/world/CachedTile.java

//! Port notes: Java's `CachedTile extends Tile` overrides `preChanged` and `changeBuild` (and `MapIO.generatePreview` an
//! anonymous subclass overrides `setBlock(Block)`); `Tile` is a concrete struct here, so those methods check the `cached`
//! flag (`Tile::cached`, `Tile::cached_set_block`). A `CachedTile` is a `Tile` created by `CachedTile::new()`.

use std::rc::Rc;

use crate::world::block::BlockT;
use crate::world::tile::Tile;

/// A tile which does not trigger change events and whose entity types are cached.
/// Prevents garbage when loading previews.
pub struct CachedTile;

impl CachedTile {
    /// `CachedTile()`
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Rc<Tile> {
        Self::new_with_set_block(None)
    }

    /// `CachedTile()` of an anonymous subclass that overrides `setBlock(Block type)`.
    pub fn new_with_set_block(set_block: Option<Rc<dyn Fn(&Rc<Tile>, &'static dyn BlockT)>>) -> Rc<Tile> {
        let mut t = Tile::new(0, 0);
        // `Rc<Tile>` is unique here: set the flag in place
        Rc::get_mut(&mut t).expect("unique tile").cached = true;
        *t.cached_set_block.borrow_mut() = set_block;
        t
    }
}

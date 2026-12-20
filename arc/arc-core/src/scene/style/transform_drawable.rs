// port of: Arc-160.8/arc-core/src/arc/scene/style/TransformDrawable.java

//! A drawable that supports scale and rotation.

use super::drawable::Drawable;

/// Marker for the drawables whose `draw_transformed` honours scale and rotation (Java `instanceof TransformDrawable`, see
/// [`Drawable::as_transform`]).
pub trait TransformDrawable: Drawable {}

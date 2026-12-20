// port of: Arc-160.8/arc-core/src/arc/util/Scaling.java

//! Various scaling types for fitting one rectangle into another.
//!
//! Port notes: Java returns a shared static `Vec2` from `apply` ("should never be cached"); here the
//! result is returned by value, which is observably the same for every caller that follows that rule.

use crate::math::geom::vec2::Vec2;

crate::java_enum! {
    pub enum Scaling {
        /// Scales the source to fit the target while keeping the same aspect ratio. This may cause the source to be smaller than the
        /// target in one direction.
        fit,
        /// Scales the source to fit the target if it is larger, otherwise does not scale.
        bounded,
        /// Scales the source to fill the target while keeping the same aspect ratio. This may cause the source to be larger than the
        /// target in one direction.
        fill,
        /// Scales the source to fill the target in the x direction while keeping the same aspect ratio. This may cause the source to be
        /// smaller or larger than the target in the y direction.
        fillX,
        /// Scales the source to fill the target in the y direction while keeping the same aspect ratio. This may cause the source to be
        /// smaller or larger than the target in the x direction.
        fillY,
        /// Scales the source to fill the target. This may cause the source to not keep the same aspect ratio.
        stretch,
        /// Scales the source to fill the target in the x direction, without changing the y direction. This may cause the source to not
        /// keep the same aspect ratio.
        stretchX,
        /// Scales the source to fill the target in the y direction, without changing the x direction. This may cause the source to not
        /// keep the same aspect ratio.
        stretchY,
        /// The source is not scaled.
        none,
    }
}

impl Scaling {
    /// Returns the size of the source scaled to the target.
    pub fn apply(self, source_width: f32, source_height: f32, target_width: f32, target_height: f32) -> Vec2 {
        let mut temp = Vec2::new(0.0, 0.0);
        match self {
            Scaling::fit => {
                let target_ratio = target_height / target_width;
                let source_ratio = source_height / source_width;
                let scale = if target_ratio > source_ratio { target_width / source_width } else { target_height / source_height };
                temp.x = source_width * scale;
                temp.y = source_height * scale;
            }
            Scaling::fill => {
                let target_ratio = target_height / target_width;
                let source_ratio = source_height / source_width;
                let scale = if target_ratio < source_ratio { target_width / source_width } else { target_height / source_height };
                temp.x = source_width * scale;
                temp.y = source_height * scale;
            }
            Scaling::fillX => {
                let scale = target_width / source_width;
                temp.x = source_width * scale;
                temp.y = source_height * scale;
            }
            Scaling::fillY => {
                let scale = target_height / source_height;
                temp.x = source_width * scale;
                temp.y = source_height * scale;
            }
            Scaling::stretch => {
                temp.x = target_width;
                temp.y = target_height;
            }
            Scaling::stretchX => {
                temp.x = target_width;
                temp.y = source_height;
            }
            Scaling::stretchY => {
                temp.x = source_width;
                temp.y = target_height;
            }
            Scaling::bounded => {
                return if source_height > target_height || source_width > target_width {
                    Scaling::fit.apply(source_width, source_height, target_width, target_height)
                } else {
                    Scaling::none.apply(source_width, source_height, target_width, target_height)
                };
            }
            Scaling::none => {
                temp.x = source_width;
                temp.y = source_height;
            }
        }
        temp
    }
}

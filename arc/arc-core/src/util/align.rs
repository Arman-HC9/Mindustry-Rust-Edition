// port of: Arc-160.8/arc-core/src/arc/util/Align.java

/// Provides bit flag constants for alignment.
pub struct Align;

impl Align {
    pub const center: i32 = 1;
    pub const top: i32 = 1 << 1;
    pub const bottom: i32 = 1 << 2;
    pub const left: i32 = 1 << 3;
    pub const right: i32 = 1 << 4;

    pub const topLeft: i32 = Self::top | Self::left;
    pub const topRight: i32 = Self::top | Self::right;
    pub const bottomLeft: i32 = Self::bottom | Self::left;
    pub const bottomRight: i32 = Self::bottom | Self::right;

    pub fn is_left(align: i32) -> bool {
        (align & Self::left) != 0
    }

    pub fn is_right(align: i32) -> bool {
        (align & Self::right) != 0
    }

    pub fn is_top(align: i32) -> bool {
        (align & Self::top) != 0
    }

    pub fn is_bottom(align: i32) -> bool {
        (align & Self::bottom) != 0
    }

    pub fn is_center_vertical(align: i32) -> bool {
        (align & Self::top) == 0 && (align & Self::bottom) == 0
    }

    pub fn is_center_horizontal(align: i32) -> bool {
        (align & Self::left) == 0 && (align & Self::right) == 0
    }

    pub fn to_string(align: i32) -> String {
        let mut buffer = String::with_capacity(13);
        if (align & Self::top) != 0 {
            buffer.push_str("top,");
        } else if (align & Self::bottom) != 0 {
            buffer.push_str("bottom,");
        } else {
            buffer.push_str("center,");
        }
        if (align & Self::left) != 0 {
            buffer.push_str("left");
        } else if (align & Self::right) != 0 {
            buffer.push_str("right");
        } else {
            buffer.push_str("center");
        }
        buffer
    }
}

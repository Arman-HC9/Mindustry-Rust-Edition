// port of: Mindustry-160.8/core/src/mindustry/logic/LMarkerControl.java

arc_core::java_enum! {
    pub enum LMarkerControl {
        remove,
        world,
        minimap,
        light,
        autoscale,
        pos,
        endPos,
        drawLayer,
        color,
        radius,
        stroke,
        outline,
        rotation,
        shape,
        arc,
        flushText,
        fontSize,
        textHeight,
        textAlign,
        lineAlign,
        labelFlags,
        texture,
        textureSize,
        posi,
        uvi,
        colori,
    }
}

impl LMarkerControl {
    /// `all`
    pub const all: &'static [LMarkerControl] = <LMarkerControl as arc_core::rt::java::JavaEnum>::ALL;

    /// `params`
    pub fn params(self) -> &'static [&'static str] {
        match self {
            LMarkerControl::remove => &[],
            LMarkerControl::world => &["truefalse"],
            LMarkerControl::minimap => &["truefalse"],
            LMarkerControl::light => &["truefalse"],
            LMarkerControl::autoscale => &["truefalse"],
            LMarkerControl::pos => &["x", "y"],
            LMarkerControl::endPos => &["x", "y"],
            LMarkerControl::drawLayer => &["layer"],
            LMarkerControl::color => &["color"],
            LMarkerControl::radius => &["radius"],
            LMarkerControl::stroke => &["stroke"],
            LMarkerControl::outline => &["outline"],
            LMarkerControl::rotation => &["rotation"],
            LMarkerControl::shape => &["sides", "fill", "outline"],
            LMarkerControl::arc => &["start", "end"],
            LMarkerControl::flushText => &["fetch"],
            LMarkerControl::fontSize => &["size"],
            LMarkerControl::textHeight => &["height"],
            LMarkerControl::textAlign => &["align"],
            LMarkerControl::lineAlign => &["align"],
            LMarkerControl::labelFlags => &["background", "outline"],
            LMarkerControl::texture => &["printFlush", "name"],
            LMarkerControl::textureSize => &["width", "height"],
            LMarkerControl::posi => &["index", "x", "y"],
            LMarkerControl::uvi => &["index", "x", "y"],
            LMarkerControl::colori => &["index", "color"],
        }
    }
}

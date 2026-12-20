// port of: Arc-160.8/arc-core/src/arc/graphics/gl/HdpiMode.java

crate::java_enum! {
    pub enum HdpiMode {
        /// mouse coordinates, `Graphics#getWidth()` and `Graphics#getHeight()` will return logical coordinates according to
        /// the system defined HDPI scaling. Rendering will be performed to a backbuffer at raw resolution. Use `HdpiUtils`
        /// when calling `GL20#glScissor` or `GL20#glViewport` which expect raw coordinates.
        logical,
        /// Mouse coordinates, `Graphics#getWidth()` and `Graphics#getHeight()` will return raw pixel coordinates
        /// irrespective of the system defined HDPI scaling.
        pixels,
    }
}

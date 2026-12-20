// port of: Arc-160.8/arc-core/src/arc/graphics/VertexAttribute.java

//! A single vertex attribute defined by its number of components and its shader alias. The number of components
//! defines how many components the attribute has. The alias defines to which shader attribute this attribute should bind. The alias
//! is used by a `Mesh` when drawing with a `Shader`.

use crate::graphics::gl::shader::Shader;
use crate::graphics::gl20::*;
use crate::graphics::gl30::*;

#[derive(Clone, Debug, PartialEq)]
pub struct VertexAttribute {
    /// the number of components this attribute has
    pub components: i32,
    /// For fixed types, whether the values are normalized to either -1f and +1f (signed) or 0f and +1f (unsigned)
    pub normalized: bool,
    /// the OpenGL type of each component, e.g. `GL_FLOAT` or `GL_UNSIGNED_BYTE`
    pub type_: i32,
    /// the alias for the attribute used in a `Shader`
    pub alias: String,
    /// the size (in bytes) of this attribute
    pub size: i32,
}

impl VertexAttribute {
    /// `VertexAttribute.position`
    pub fn position() -> Self {
        Self::new(2, Shader::positionAttribute)
    }
    /// `VertexAttribute.position3`
    pub fn position3() -> Self {
        Self::new(3, Shader::positionAttribute)
    }
    /// `VertexAttribute.packedPosition`
    pub fn packed_position() -> Self {
        Self::new_typed(2, GL_UNSIGNED_SHORT, true, Shader::positionAttribute)
    }
    /// `VertexAttribute.texCoords`
    pub fn tex_coords() -> Self {
        Self::new(2, &format!("{}0", Shader::texcoordAttribute))
    }
    /// `VertexAttribute.packedTexCoords`
    pub fn packed_tex_coords() -> Self {
        Self::new_typed(2, GL_UNSIGNED_SHORT, true, &format!("{}0", Shader::texcoordAttribute))
    }
    /// `VertexAttribute.normal`
    pub fn normal() -> Self {
        Self::new(3, Shader::normalAttribute)
    }
    /// `VertexAttribute.packedNormal`
    pub fn packed_normal() -> Self {
        Self::new_typed(4, GL_INT_2_10_10_10_REV, true, Shader::normalAttribute)
    }
    /// `VertexAttribute.color`
    pub fn color() -> Self {
        Self::new_typed(4, GL_UNSIGNED_BYTE, true, Shader::colorAttribute)
    }
    /// `VertexAttribute.mixColor`
    pub fn mix_color() -> Self {
        Self::new_typed(4, GL_UNSIGNED_BYTE, true, Shader::mixColorAttribute)
    }

    /// `VertexAttribute(int components, String alias)`: the GL data type is `GL_FLOAT`.
    pub fn new(components: i32, alias: &str) -> Self {
        Self::new_typed(components, GL_FLOAT, false, alias)
    }

    /// `VertexAttribute(int components, int type, boolean normalized, String alias)`
    ///
    /// Since `Mesh` stores vertex data in 32bit floats, the total size of this attribute (type size times number
    /// of components) must be a multiple of four bytes.
    pub fn new_typed(components: i32, type_: i32, normalized: bool, alias: &str) -> Self {
        //calculate final size based on components & type
        let real_size = match type_ {
            GL_FLOAT | GL_FIXED => 4 * components,
            GL_INT_2_10_10_10_REV | GL_UNSIGNED_INT_2_10_10_10_REV | GL_UNSIGNED_BYTE | GL_BYTE => components,
            GL_UNSIGNED_SHORT | GL_HALF_FLOAT | GL_SHORT => 2 * components,
            _ => 0,
        };
        VertexAttribute { components, normalized, type_, alias: alias.to_string(), size: real_size }
    }
}

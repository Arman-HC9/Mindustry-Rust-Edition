// port of: Arc-160.8/arc-core/src/arc/graphics/gl/VertexData.java

//! A VertexData instance holds vertices for rendering with OpenGL. It might be implemented as a vertex array or a vertex
//! buffer object.
//!
//! Port notes: the Java implementations keep a reference to their `Mesh` to read `mesh.attributes` and `mesh.vertexSize`
//! (both final): they keep a [`VertexLayout`] (the same values, shared) instead, avoiding a mesh ↔ data cycle.

use std::rc::Rc;

use super::index_data::IndexData;
use super::shader::Shader;
use crate::graphics::gl20::GL_UNSIGNED_SHORT;
use crate::graphics::gl_class::Gl;
use crate::graphics::vertex_attribute::VertexAttribute;
use crate::rt::nio_typed::FloatBuffer;
use crate::util::disposable::Disposable;

/// `mesh.attributes` and `mesh.vertexSize`, shared by a mesh and its vertex data.
#[derive(Clone, Debug)]
pub struct VertexLayout {
    pub attributes: Rc<[VertexAttribute]>,
    /// the size of a single vertex in bytes
    pub vertex_size: i32,
}

pub trait VertexData: Disposable {
    fn render(&mut self, indices: &mut dyn IndexData, primitive_type: i32, offset: i32, count: i32) {
        if indices.size() > 0 {
            if count + offset > indices.max() {
                panic!(
                    "ArcRuntimeException: Mesh attempting to access memory outside of the index buffer (count: {count}, offset: {offset}, max: {})",
                    indices.max()
                );
            }
            Gl::draw_elements_offset(primitive_type, count, GL_UNSIGNED_SHORT, offset * 2);
        } else {
            Gl::draw_arrays(primitive_type, offset, count);
        }
    }

    /// @return the number of vertices this VertexData stores
    fn size(&self) -> i32;

    /// @return the number of vertices this VertexData can store
    fn max(&self) -> i32;

    /// Sets the vertices of this VertexData, discarding the old vertex data. The count must equal the number of floats per vertex
    /// times the number of vertices to be copied to this VertexData.
    ///
    /// This can be called in between calls to bind and unbind. The vertex data will be updated instantly.
    /// @param vertices the vertex data
    /// @param offset the offset to start copying the data from
    /// @param count the number of floats to copy
    fn set(&mut self, vertices: &[f32], offset: i32, count: i32);

    /// Update (a portion of) the vertices. Does not resize the backing buffer.
    /// @param vertices the vertex data
    /// @param sourceOffset the offset to start copying the data from
    /// @param count the number of floats to copy
    fn update(&mut self, target_offset: i32, vertices: &[f32], source_offset: i32, count: i32);

    /// Returns the underlying FloatBuffer and marks it as dirty, causing the buffer contents to be uploaded on the next call to
    /// bind. If you need immediate uploading use `set`; Any modifications made to the Buffer
    /// *after* the call to bind will not automatically be uploaded.
    /// @return the underlying FloatBuffer holding the vertex data.
    fn buffer(&mut self) -> &mut FloatBuffer;

    /// The underlying FloatBuffer without marking it dirty (Java code that keeps the `buffer()` reference in a field and
    /// writes to it later, like `SpriteBatch`).
    fn buffer_field(&mut self) -> &mut FloatBuffer;

    /// Binds this VertexData for rendering via glDrawArrays or glDrawElements.
    fn bind(&mut self, shader: &Shader);

    /// Unbinds this VertexData.
    fn unbind(&mut self, shader: &Shader);
}

// port of: Arc-160.8/arc-core/src/arc/graphics/Mesh.java

//! A Mesh holds vertices composed of attributes specified by an array of `VertexAttribute` instances. The vertices are held
//! either in VRAM in form of vertex buffer objects or in RAM in form of vertex arrays. The former variant is more performant,
//! and is preferred over vertex arrays if hardware supports it.
//!
//! Meshes are automatically managed. If the OpenGL context is lost all vertex buffer objects get invalidated and must be
//! reloaded when the context is recreated. This only happens on Android when a user switches to another application or receives
//! an incoming call. A managed Mesh will be reloaded automagically so you don't have to do this manually.
//!
//! A Mesh consists of vertices and optionally indices which specify which vertices define a triangle. Each vertex is composed of
//! attributes such as position, normal, color or texture coordinate. Note that not all of this attributes must be given, except
//! for position which is non-optional. Each attribute has an alias which is used when rendering a Mesh in OpenGL ES 2.0. The alias
//! is used to bind a specific vertex attribute to a shader attribute. The shader source and the alias of the attribute must match
//! exactly for this to work.
//! @author mzechner, Dave Clayton <contact@redskyforge.com>, Xoppa
//!
//! Port notes: `indices` is shared (`Rc<RefCell<dyn IndexData>>`): batches point several meshes at `SpriteIndices.get()`.
//! The vertex data reads the mesh layout from a shared [`VertexLayout`] instead of a back reference to the mesh.

use std::cell::RefCell;
use std::rc::Rc;

use crate::core::Core;
use crate::graphics::gl::index_array::IndexArray;
use crate::graphics::gl::index_buffer_object::IndexBufferObject;
use crate::graphics::gl::shader::Shader;
use crate::graphics::gl::sprite_indices::IndexDataRef;
use crate::graphics::gl::vertex_array::VertexArray;
use crate::graphics::gl::vertex_buffer_object::VertexBufferObject;
use crate::graphics::gl::vertex_buffer_object_with_vao::VertexBufferObjectWithVAO;
use crate::graphics::gl::vertex_data::{VertexData, VertexLayout};
use crate::graphics::vertex_attribute::VertexAttribute;
use crate::rt::nio_typed::{FloatBuffer, ShortBuffer};
use crate::util::disposable::Disposable;

pub struct Mesh {
    /// The size of one vertex, in bytes.
    pub vertex_size: i32,
    /// Do not modify.
    pub attributes: Rc<[VertexAttribute]>,
    pub vertices: Box<dyn VertexData>,
    pub indices: IndexDataRef,
    auto_bind: bool,
}

impl Mesh {
    /// `getIndicesBuffer()`: the index buffer (for direct access).
    pub fn get_indices_buffer(&self) -> std::cell::RefMut<'_, crate::rt::nio_typed::ShortBuffer> {
        std::cell::RefMut::map(self.indices.borrow_mut(), |i| i.buffer())
    }

    /// Creates a new Mesh with the given attributes.
    /// @param isStatic whether this mesh is static or not. Allows for internal optimizations.
    /// @param maxVertices the maximum number of vertices this mesh can hold
    /// @param maxIndices the maximum number of indices this mesh can hold
    /// @param attributes the `VertexAttribute`s. Each vertex attribute defines one property of a vertex such as position,
    /// normal or texture coordinate
    pub fn new(is_static: bool, max_vertices: i32, max_indices: i32, attributes: Vec<VertexAttribute>) -> Self {
        Self::new_full(false, is_static, max_vertices, max_indices, attributes)
    }

    /// Creates a new Mesh with the given attributes. This is an expert method with no error checking. Use at your own risk.
    /// @param useVertexArray whether to use VBOs or VAOs. Note that the latter is not supported with OpenGL 3.0.
    /// @param isStatic whether this mesh is static or not. Allows for internal optimizations.
    /// @param maxVertices the maximum number of vertices this mesh can hold
    /// @param maxIndices the maximum number of indices this mesh can hold
    pub fn new_full(use_vertex_array: bool, is_static: bool, max_vertices: i32, max_indices: i32, attributes: Vec<VertexAttribute>) -> Self {
        let mut count = 0;
        for attribute in &attributes {
            count += attribute.size;
        }
        let vertex_size = count;
        let attributes: Rc<[VertexAttribute]> = attributes.into();
        let layout = VertexLayout { attributes: attributes.clone(), vertex_size };
        let has_gl30 = Core::has_gl() && Core::gl30().is_some();

        let (vertices, indices): (Box<dyn VertexData>, IndexDataRef) = if use_vertex_array && !has_gl30 {
            (Box::new(VertexArray::new(max_vertices, layout)), Rc::new(RefCell::new(IndexArray::new(max_indices))))
        } else if has_gl30 {
            (
                Box::new(VertexBufferObjectWithVAO::new(is_static, max_vertices, layout)),
                Rc::new(RefCell::new(IndexBufferObject::new_static(is_static, max_indices))),
            )
        } else {
            (
                Box::new(VertexBufferObject::new(is_static, max_vertices, layout)),
                Rc::new(RefCell::new(IndexBufferObject::new_static(is_static, max_indices))),
            )
        };
        Mesh { vertex_size, attributes, vertices, indices, auto_bind: true }
    }

    /// The `mesh.attributes`/`mesh.vertexSize` pair handed to vertex data.
    pub fn layout(&self) -> VertexLayout {
        VertexLayout { attributes: self.attributes.clone(), vertex_size: self.vertex_size }
    }

    /// Sets the vertices of this Mesh. The attributes are assumed to be given in float format.
    /// @param vertices the vertices.
    /// @return the mesh for invocation chaining.
    pub fn set_vertices(&mut self, vertices: &[f32]) -> &mut Self {
        self.vertices.set(vertices, 0, vertices.len() as i32);
        self
    }

    /// Sets the vertices of this Mesh. The attributes are assumed to be given in float format.
    /// @param vertices the vertices.
    /// @param offset the offset into the vertices array
    /// @param count the number of floats to use
    /// @return the mesh for invocation chaining.
    pub fn set_vertices_range(&mut self, vertices: &[f32], offset: i32, count: i32) -> &mut Self {
        self.vertices.set(vertices, offset, count);
        self
    }

    /// Update (a portion of) the vertices. Does not resize the backing buffer.
    /// @param targetOffset the offset in number of floats of the mesh part.
    /// @param source the vertex data to update the mesh part with
    pub fn update_vertices(&mut self, target_offset: i32, source: &[f32]) -> &mut Self {
        self.update_vertices_range(target_offset, source, 0, source.len() as i32)
    }

    /// Update (a portion of) the vertices. Does not resize the backing buffer.
    /// @param targetOffset the offset in number of floats of the mesh part.
    /// @param source the vertex data to update the mesh part with
    /// @param sourceOffset the offset in number of floats within the source array
    /// @param count the number of floats to update
    pub fn update_vertices_range(&mut self, target_offset: i32, source: &[f32], source_offset: i32, count: i32) -> &mut Self {
        self.vertices.update(target_offset, source, source_offset, count);
        self
    }

    /// Sets the indices of this Mesh
    /// @param indices the indices
    /// @return the mesh for invocation chaining.
    pub fn set_indices(&mut self, indices: &[i16]) -> &mut Self {
        self.indices.borrow_mut().set(indices, 0, indices.len() as i32);
        self
    }

    /// Sets the indices of this Mesh.
    /// @param indices the indices
    /// @param offset the offset into the indices array
    /// @param count the number of indices to copy
    /// @return the mesh for invocation chaining.
    pub fn set_indices_range(&mut self, indices: &[i16], offset: i32, count: i32) -> &mut Self {
        self.indices.borrow_mut().set(indices, offset, count);
        self
    }

    /// Copies the indices from the Mesh to the short array. The short array must be large enough to hold all the Mesh's indices.
    /// @param indices the array to copy the indices to
    pub fn get_indices(&mut self, indices: &mut [i16]) {
        self.get_indices_dest(indices, 0);
    }

    /// Copies the indices from the Mesh to the short array. The short array must be large enough to hold destOffset + all the
    /// Mesh's indices.
    /// @param indices the array to copy the indices to
    /// @param destOffset the offset in the indices array to start copying
    pub fn get_indices_dest(&mut self, indices: &mut [i16], dest_offset: i32) {
        self.get_indices_from(0, indices, dest_offset);
    }

    /// Copies the remaining indices from the Mesh to the short array. The short array must be large enough to hold destOffset + all
    /// the remaining indices.
    /// @param srcOffset the zero-based offset of the first index to fetch
    /// @param indices the array to copy the indices to
    /// @param destOffset the offset in the indices array to start copying
    pub fn get_indices_from(&mut self, src_offset: i32, indices: &mut [i16], dest_offset: i32) {
        self.get_indices_range(src_offset, -1, indices, dest_offset);
    }

    /// Copies the indices from the Mesh to the short array. The short array must be large enough to hold destOffset + count
    /// indices.
    /// @param srcOffset the zero-based offset of the first index to fetch
    /// @param count the total amount of indices to copy
    /// @param indices the array to copy the indices to
    /// @param destOffset the offset in the indices array to start copying
    pub fn get_indices_range(&mut self, src_offset: i32, mut count: i32, indices: &mut [i16], dest_offset: i32) {
        let max = self.get_num_indices();
        if count < 0 {
            count = max - src_offset;
        }
        if src_offset < 0 || src_offset >= max || src_offset + count > max {
            panic!("IllegalArgumentException: Invalid range specified, offset: {src_offset}, count: {count}, max: {max}");
        }
        if (indices.len() as i32 - dest_offset) < count {
            panic!("IllegalArgumentException: not enough room in indices array, has {} shorts, needs {count}", indices.len());
        }
        let mut data = self.indices.borrow_mut();
        let buffer = data.buffer();
        let pos = buffer.position();
        buffer.set_position(src_offset);
        buffer.get_slice_range(indices, dest_offset, count);
        buffer.set_position(pos);
    }

    /// @return the number of defined indices
    pub fn get_num_indices(&self) -> i32 {
        self.indices.borrow().size()
    }

    /// @return the number of defined vertices
    pub fn get_num_vertices(&self) -> i32 {
        self.vertices.size()
    }

    /// @return the maximum number of vertices this mesh can hold
    pub fn get_max_vertices(&self) -> i32 {
        self.vertices.max()
    }

    /// @return the maximum number of indices this mesh can hold
    pub fn get_max_indices(&self) -> i32 {
        self.indices.borrow().max()
    }

    /// @return the size of a single vertex in bytes
    pub fn get_vertex_size(&self) -> i32 {
        self.vertex_size
    }

    /// Sets whether to bind the underlying `VertexArray` or `VertexBufferObject` automatically on a call to one of the
    /// render methods. Usually you want to use autobind. Manual binding is an expert functionality.
    /// @param autoBind whether to autobind meshes.
    pub fn set_auto_bind(&mut self, auto_bind: bool) {
        self.auto_bind = auto_bind;
    }

    /// Binds the underlying `VertexBufferObject` and `IndexBufferObject` if indices where given. Use this with OpenGL
    /// ES 2.0 and when auto-bind is disabled.
    pub fn bind(&mut self, shader: &Shader) {
        self.vertices.bind(shader);
        let mut indices = self.indices.borrow_mut();
        if indices.size() > 0 {
            indices.bind();
        }
    }

    /// Unbinds the underlying `VertexBufferObject` and `IndexBufferObject` is indices were given. Use this when auto-bind is disabled.
    pub fn unbind(&mut self, shader: &Shader) {
        self.vertices.unbind(shader);
        let mut indices = self.indices.borrow_mut();
        if indices.size() > 0 {
            indices.unbind();
        }
    }

    /// `render(Shader shader, int primitiveType)`
    pub fn render(&mut self, shader: &Shader, primitive_type: i32) {
        let count = if self.get_max_indices() > 0 { self.get_num_indices() } else { self.get_num_vertices() };
        self.render_full(shader, primitive_type, 0, count, self.auto_bind);
    }

    /// `render(Shader shader, int primitiveType, int offset, int count)`
    pub fn render_range(&mut self, shader: &Shader, primitive_type: i32, offset: i32, count: i32) {
        self.render_full(shader, primitive_type, offset, count, self.auto_bind);
    }

    /// Renders the mesh using the given primitive type. offset specifies the offset into either the vertex buffer or the index
    /// buffer depending on whether indices are defined. count specifies the number of vertices or indices to use thus count /
    /// #vertices per primitive primitives are rendered.
    ///
    /// This method will automatically bind each vertex attribute as specified at construction time to
    /// the respective shader attributes. The binding is based on the alias defined for each VertexAttribute.
    ///
    /// This method must only be called after the `Shader#bind()` method has been called!
    /// @param shader the shader to be used
    /// @param primitiveType the primitive type
    /// @param offset the offset into the vertex or index buffer
    /// @param count number of vertices or indices to use
    /// @param autoBind overrides the autoBind member of this Mesh
    pub fn render_full(&mut self, shader: &Shader, primitive_type: i32, offset: i32, count: i32, auto_bind: bool) {
        if count == 0 {
            return;
        }

        if auto_bind {
            self.bind(shader);
        }

        {
            let indices = self.indices.clone();
            let mut indices = indices.borrow_mut();
            self.vertices.render(&mut *indices, primitive_type, offset, count);
        }

        if auto_bind {
            self.unbind(shader);
        }
    }

    /// @return the backing FloatBuffer holding the vertices. Does not have to be a direct buffer on Android!
    pub fn get_vertices_buffer(&mut self) -> &mut FloatBuffer {
        self.vertices.buffer()
    }

    /// @return the backing shortbuffer holding the indices (Java: `getIndicesBuffer()`), through `f`.
    pub fn with_indices_buffer<R>(&self, f: impl FnOnce(&mut ShortBuffer) -> R) -> R {
        f(self.indices.borrow_mut().buffer())
    }
}

impl Disposable for Mesh {
    /// Frees all resources associated with this Mesh
    fn dispose(&mut self) {
        self.vertices.dispose();
        self.indices.borrow_mut().dispose();
    }
}

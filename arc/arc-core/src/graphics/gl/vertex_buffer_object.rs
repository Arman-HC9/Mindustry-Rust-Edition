// port of: Arc-160.8/arc-core/src/arc/graphics/gl/VertexBufferObject.java

//! A `VertexData` implementation based on OpenGL vertex buffer objects.
//!
//! If the OpenGL ES context was lost you can call `invalidate()` to recreate a new OpenGL vertex buffer object.
//!
//! The data is bound via glVertexAttribPointer() according to the attribute aliases specified via `VertexAttribute`
//! in the constructor.
//!
//! VertexBufferObjects must be disposed via the `dispose()` method when no longer needed
//! @author mzechner, Dave Clayton <contact@redskyforge.com>

use super::shader::Shader;
use super::vertex_data::{VertexData, VertexLayout};
use crate::graphics::gl_class::Gl;
use crate::rt::nio::ByteBuffer;
use crate::rt::nio_typed::{Buffer, FloatBuffer};
use crate::util::buffers::Buffers;
use crate::util::disposable::Disposable;

pub struct VertexBufferObject {
    pub dirty: bool,
    pub bound: bool,
    pub created: bool,
    mesh: VertexLayout,
    buffer: FloatBuffer,
    byte_buffer: Option<ByteBuffer>,
    owns_buffer: bool,
    buffer_handle: i32,
    usage: i32,
}

impl VertexBufferObject {
    /// Constructs a new interleaved VertexBufferObject.
    /// @param isStatic whether the vertex data is static.
    /// @param numVertices the maximum number of vertices
    pub fn new(is_static: bool, num_vertices: i32, mesh: VertexLayout) -> Self {
        let usage = if is_static { Gl::staticDraw } else { Gl::dynamicDraw };
        let mut data = Buffers::new_unsafe_byte_buffer(mesh.vertex_size * num_vertices);
        data.set_limit(0);
        let mut v = VertexBufferObject {
            dirty: false,
            bound: false,
            created: false,
            mesh,
            buffer: FloatBuffer::allocate(0),
            byte_buffer: None,
            owns_buffer: false,
            buffer_handle: 0,
            usage,
        };
        v.set_buffer(data, true);
        v
    }

    fn bb(&mut self) -> &mut ByteBuffer {
        self.byte_buffer.as_mut().unwrap()
    }

    /// Low level method to reset the buffer and attributes to the specified values. Use with care!
    /// (Java: `setBuffer(Buffer data, boolean ownsBuffer)`; only a ByteBuffer is supported, as in Java.)
    pub fn set_buffer(&mut self, mut data: ByteBuffer, owns_buffer: bool) {
        if self.bound {
            panic!("ArcRuntimeException: Cannot change attributes while VBO is bound");
        }
        if self.owns_buffer {
            if let Some(b) = &self.byte_buffer {
                Buffers::dispose_unsafe_byte_buffer(b);
            }
        }
        self.owns_buffer = owns_buffer;
        let l = data.limit();
        let cap = data.capacity();
        data.set_limit(cap);
        self.buffer = data.as_float_buffer();
        data.set_limit(l);
        self.buffer.set_limit(l / 4);
        self.byte_buffer = Some(data);
    }

    fn upload(&mut self) {
        let usage = self.usage;
        let bb = self.byte_buffer.as_ref().unwrap();
        Gl::buffer_data(Gl::arrayBuffer, bb.limit(), Some(bb as &dyn Buffer), usage);
    }

    fn buffer_changed(&mut self) {
        if self.bound {
            self.upload();
            self.dirty = false;
        }
    }

    /// Binds the buffer and updates data if necessary. Does not activate/deactivate attributes.
    /// Advanced use only.
    pub fn bind_buffer(&mut self) {
        if !self.created {
            self.buffer_handle = Gl::gen_buffer();
            self.created = true;
        }
        Gl::bind_buffer(Gl::arrayBuffer, self.buffer_handle);
        if self.dirty {
            let l = self.buffer.limit() * 4;
            self.bb().set_limit(l);
            self.upload();
            self.dirty = false;
        }
        self.bound = true;
    }
}

impl Disposable for VertexBufferObject {
    /// Disposes of all resources this VertexBufferObject uses.
    fn dispose(&mut self) {
        Gl::bind_buffer(Gl::arrayBuffer, 0);
        Gl::delete_buffer(self.buffer_handle);
        self.buffer_handle = 0;
        if self.owns_buffer {
            if let Some(b) = &self.byte_buffer {
                Buffers::dispose_unsafe_byte_buffer(b);
            }
        }
    }
}

impl VertexData for VertexBufferObject {
    fn size(&self) -> i32 {
        self.buffer.limit() * 4 / self.mesh.vertex_size
    }

    fn max(&self) -> i32 {
        self.byte_buffer.as_ref().unwrap().capacity() / self.mesh.vertex_size
    }

    fn buffer_field(&mut self) -> &mut FloatBuffer {
        &mut self.buffer
    }

    fn buffer(&mut self) -> &mut FloatBuffer {
        self.dirty = true;
        &mut self.buffer
    }

    fn set(&mut self, vertices: &[f32], offset: i32, count: i32) {
        self.dirty = true;
        Buffers::copy_floats(vertices, self.bb(), count, offset);
        self.buffer.set_position(0);
        self.buffer.set_limit(count);
        self.buffer_changed();
    }

    fn update(&mut self, target_offset: i32, vertices: &[f32], source_offset: i32, count: i32) {
        self.dirty = true;
        let bb = self.bb();
        let pos = bb.position();
        bb.set_position(target_offset * 4);
        Buffers::copy_floats_keep_limit(vertices, source_offset, count, bb);
        bb.set_position(pos);
        self.buffer.set_position(0);
        self.buffer_changed();
    }

    /// Binds this VertexBufferObject for rendering via glDrawArrays or glDrawElements
    /// @param shader the shader
    fn bind(&mut self, shader: &Shader) {
        self.bind_buffer();
        let mut offset = 0;
        for attribute in self.mesh.attributes.iter() {
            let location = shader.get_attribute_location(&attribute.alias);
            let aoffset = offset;
            offset += attribute.size;
            if location < 0 {
                continue;
            }
            Gl::enable_vertex_attrib_array(location);
            Gl::vertex_attrib_pointer_offset(location, attribute.components, attribute.type_, attribute.normalized, self.mesh.vertex_size, aoffset);
        }
    }

    fn unbind(&mut self, shader: &Shader) {
        for attribute in self.mesh.attributes.iter() {
            shader.disable_vertex_attribute(&attribute.alias);
        }
        Gl::bind_buffer(Gl::arrayBuffer, 0);
        self.bound = false;
    }
}

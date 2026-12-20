// port of: Arc-160.8/arc-core/src/arc/graphics/gl/VertexBufferObjectWithVAO.java

//! A `VertexData` implementation that uses vertex buffer objects and vertex array objects.
//! (This is required for OpenGL 3.0+ core profiles. In particular, the default VAO has been
//! deprecated, as has the use of client memory for passing vertex attributes.) Use of VAOs should
//! give a slight performance benefit since you don't have to bind the attributes on every draw
//! anymore.
//!
//! If the OpenGL ES context was lost you can call `invalidate()` to recreate a new OpenGL vertex buffer object.
//!
//! VertexBufferObjectWithVAO objects must be disposed via the `dispose()` method when no longer needed
//!
//! Code adapted from `VertexBufferObject`.
//! @author mzechner, Dave Clayton <contact@redskyforge.com>, Nate Austin <nate.austin gmail>

use std::cell::RefCell;

use super::shader::Shader;
use super::vertex_data::{VertexData, VertexLayout};
use crate::core::Core;
use crate::graphics::gl20::{GL_STATIC_DRAW, GL_STREAM_DRAW};
use crate::graphics::gl_class::Gl;
use crate::rt::nio::ByteBuffer;
use crate::rt::nio_typed::{Buffer, FloatBuffer, IntBuffer};
use crate::struct_::int_seq::IntSeq;
use crate::util::buffers::Buffers;
use crate::util::disposable::Disposable;

thread_local! {
    static TMP_HANDLE: RefCell<IntBuffer> = RefCell::new(Buffers::new_int_buffer(1));
}

pub struct VertexBufferObjectWithVAO {
    mesh: VertexLayout,
    buffer: FloatBuffer,
    byte_buffer: ByteBuffer,
    pub is_static: bool,
    usage: i32,
    buffer_handle: i32,
    is_dirty: bool,
    is_bound: bool,
    vao_handle: i32,
    cached_locations: IntSeq,
    created: bool,
}

impl VertexBufferObjectWithVAO {
    /// Constructs a new interleaved VertexBufferObjectWithVAO.
    /// @param isStatic whether the vertex data is static.
    /// @param numVertices the maximum number of vertices
    pub fn new(is_static: bool, num_vertices: i32, mesh: VertexLayout) -> Self {
        let mut byte_buffer = Buffers::new_unsafe_byte_buffer(mesh.vertex_size * num_vertices);
        let mut buffer = byte_buffer.as_float_buffer();
        buffer.flip();
        byte_buffer.flip();
        VertexBufferObjectWithVAO {
            mesh,
            buffer,
            byte_buffer,
            is_static,
            usage: if is_static { GL_STATIC_DRAW } else { GL_STREAM_DRAW },
            buffer_handle: 0,
            is_dirty: false,
            is_bound: false,
            vao_handle: -1,
            cached_locations: IntSeq::new(),
            created: false,
        }
    }

    fn upload(&self) {
        Gl::buffer_data(Gl::arrayBuffer, self.byte_buffer.limit(), Some(&self.byte_buffer as &dyn Buffer), self.usage);
    }

    fn buffer_changed(&mut self) {
        if self.is_bound {
            self.upload();
            self.is_dirty = false;
        }
    }

    fn gl30() -> &'static mut dyn crate::graphics::gl30::GL30 {
        Core::gl30().unwrap_or_else(|| panic!("NullPointerException: Core.gl30 is null"))
    }

    fn bind_attributes(&mut self, shader: &Shader) {
        let mut still_valid = self.cached_locations.size != 0;
        if still_valid {
            let mut i = 0;
            while still_valid && i < self.mesh.attributes.len() {
                let attribute = &self.mesh.attributes[i];
                let location = shader.get_attribute_location(&attribute.alias);
                still_valid = location == self.cached_locations.get(i as i32);
                i += 1;
            }
        }
        if !still_valid {
            Gl::bind_buffer(Gl::arrayBuffer, self.buffer_handle);
            self.unbind_attributes(shader);
            self.cached_locations.clear();

            let mut offset = 0;
            for i in 0..self.mesh.attributes.len() {
                let attribute = &self.mesh.attributes[i];
                self.cached_locations.add(shader.get_attribute_location(&attribute.alias));
                let aoffset = offset;
                offset += attribute.size;

                let location = self.cached_locations.get(i as i32);
                if location < 0 {
                    continue;
                }

                Gl::enable_vertex_attrib_array(location);
                Gl::vertex_attrib_pointer_offset(location, attribute.components, attribute.type_, attribute.normalized, self.mesh.vertex_size, aoffset);
            }
        }
    }

    fn unbind_attributes(&mut self, _shader: &Shader) {
        if self.cached_locations.size == 0 {
            return;
        }
        for i in 0..self.mesh.attributes.len() {
            let location = self.cached_locations.get(i as i32);
            if location < 0 {
                continue;
            }
            Gl::disable_vertex_attrib_array(location);
        }
    }

    fn bind_data(&mut self) {
        if self.is_dirty {
            Gl::bind_buffer(Gl::arrayBuffer, self.buffer_handle);
            let l = self.buffer.limit() * 4;
            self.byte_buffer.set_limit(l);
            self.upload();
            self.is_dirty = false;
        }
    }

    fn delete_vao(&mut self) {
        if self.vao_handle != -1 {
            let handle = self.vao_handle;
            TMP_HANDLE.with(|t| {
                let mut t = t.borrow_mut();
                t.clear();
                t.put(handle);
                t.flip();
                Self::gl30().gl_delete_vertex_arrays(1, &t);
            });
            self.vao_handle = -1;
        }
    }
}

impl Disposable for VertexBufferObjectWithVAO {
    /// Disposes of all resources this VertexBufferObject uses.
    fn dispose(&mut self) {
        Gl::bind_buffer(Gl::arrayBuffer, 0);
        Gl::delete_buffer(self.buffer_handle);
        self.buffer_handle = 0;
        Buffers::dispose_unsafe_byte_buffer(&self.byte_buffer);
        self.delete_vao();
    }
}

impl VertexData for VertexBufferObjectWithVAO {
    fn size(&self) -> i32 {
        self.buffer.limit() * 4 / self.mesh.vertex_size
    }

    fn max(&self) -> i32 {
        self.byte_buffer.capacity() / self.mesh.vertex_size
    }

    fn buffer_field(&mut self) -> &mut FloatBuffer {
        &mut self.buffer
    }

    fn buffer(&mut self) -> &mut FloatBuffer {
        self.is_dirty = true;
        &mut self.buffer
    }

    fn set(&mut self, vertices: &[f32], offset: i32, count: i32) {
        self.is_dirty = true;
        Buffers::copy_floats(vertices, &mut self.byte_buffer, count, offset);
        self.buffer.set_position(0);
        self.buffer.set_limit(count);
        self.buffer_changed();
    }

    fn update(&mut self, target_offset: i32, vertices: &[f32], source_offset: i32, count: i32) {
        self.is_dirty = true;
        let pos = self.byte_buffer.position();
        self.byte_buffer.set_position(target_offset * 4);
        Buffers::copy_floats_keep_limit(vertices, source_offset, count, &mut self.byte_buffer);
        self.byte_buffer.set_position(pos);
        self.buffer.set_position(0);
        self.buffer_changed();
    }

    /// Binds this VertexBufferObject for rendering via glDrawArrays or glDrawElements
    /// @param shader the shader
    fn bind(&mut self, shader: &Shader) {
        if !self.created {
            self.buffer_handle = Gl::gen_buffer();
            self.vao_handle = TMP_HANDLE.with(|t| {
                let mut t = t.borrow_mut();
                t.clear();
                Self::gl30().gl_gen_vertex_arrays(1, &t);
                t.get()
            });
            self.created = true;
        }

        Self::gl30().gl_bind_vertex_array(self.vao_handle);

        self.bind_attributes(shader);

        //if our data has changed upload it:
        self.bind_data();

        self.is_bound = true;
    }

    /// Unbinds this VertexBufferObject.
    /// @param shader the shader
    fn unbind(&mut self, _shader: &Shader) {
        Self::gl30().gl_bind_vertex_array(0);
        self.is_bound = false;
    }
}

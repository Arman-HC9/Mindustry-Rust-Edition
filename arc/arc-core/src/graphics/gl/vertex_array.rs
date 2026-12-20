// port of: Arc-160.8/arc-core/src/arc/graphics/gl/VertexArray.java

//! Convenience class for working with OpenGL vertex arrays. It interleaves all data in the order you specified in the
//! constructor via `VertexAttribute`.
//!
//! This class is not compatible with OpenGL 3+ core profiles. For this `VertexBufferObject`s are needed.
//! @author mzechner, Dave Clayton <contact@redskyforge.com>

use super::index_data::IndexData;
use super::shader::Shader;
use super::vertex_data::{VertexData, VertexLayout};
use crate::graphics::gl20::{GL_FLOAT, GL_UNSIGNED_SHORT};
use crate::graphics::gl_class::Gl;
use crate::rt::nio::ByteBuffer;
use crate::rt::nio_typed::{Buffer, FloatBuffer};
use crate::util::buffers::Buffers;
use crate::util::disposable::Disposable;

pub struct VertexArray {
    mesh: VertexLayout,
    buffer: FloatBuffer,
    byte_buffer: ByteBuffer,
    is_bound: bool,
}

impl VertexArray {
    /// Constructs a new interleaved VertexArray
    /// @param numVertices the maximum number of vertices
    pub fn new(num_vertices: i32, mesh: VertexLayout) -> Self {
        let mut byte_buffer = Buffers::new_unsafe_byte_buffer(mesh.vertex_size * num_vertices);
        let mut buffer = byte_buffer.as_float_buffer();
        buffer.flip();
        byte_buffer.flip();
        VertexArray { mesh, buffer, byte_buffer, is_bound: false }
    }

    pub fn is_bound(&self) -> bool {
        self.is_bound
    }
}

impl Disposable for VertexArray {
    fn dispose(&mut self) {
        Buffers::dispose_unsafe_byte_buffer(&self.byte_buffer);
    }
}

impl VertexData for VertexArray {
    fn render(&mut self, indices: &mut dyn IndexData, primitive_type: i32, offset: i32, count: i32) {
        if indices.size() > 0 {
            let buffer = indices.buffer();
            let old_position = buffer.position();
            let old_limit = buffer.limit();
            buffer.set_position(offset);
            buffer.set_limit(offset + count);
            Gl::draw_elements(primitive_type, count, GL_UNSIGNED_SHORT, Some(&*buffer as &dyn Buffer));
            buffer.set_position(old_position);
            buffer.set_limit(old_limit);
        } else {
            Gl::draw_arrays(primitive_type, offset, count);
        }
    }

    fn buffer_field(&mut self) -> &mut FloatBuffer {
        &mut self.buffer
    }

    fn buffer(&mut self) -> &mut FloatBuffer {
        &mut self.buffer
    }

    fn size(&self) -> i32 {
        self.buffer.limit() * 4 / self.mesh.vertex_size
    }

    fn max(&self) -> i32 {
        self.byte_buffer.capacity() / self.mesh.vertex_size
    }

    fn set(&mut self, vertices: &[f32], offset: i32, count: i32) {
        Buffers::copy_floats(vertices, &mut self.byte_buffer, count, offset);
        self.buffer.set_position(0);
        self.buffer.set_limit(count);
    }

    fn update(&mut self, target_offset: i32, vertices: &[f32], source_offset: i32, count: i32) {
        let pos = self.byte_buffer.position();
        self.byte_buffer.set_position(target_offset * 4);
        Buffers::copy_floats_keep_limit(vertices, source_offset, count, &mut self.byte_buffer);
        self.byte_buffer.set_position(pos);
    }

    fn bind(&mut self, shader: &Shader) {
        let limit = self.buffer.limit() * 4;
        self.byte_buffer.set_limit(limit);

        let mut offset = 0;
        for attribute in self.mesh.attributes.iter() {
            let location = shader.get_attribute_location(&attribute.alias);
            let aoffset = offset;
            offset += attribute.size;
            if location < 0 {
                continue;
            }
            Gl::enable_vertex_attrib_array(location);

            if attribute.type_ == GL_FLOAT {
                self.buffer.set_position(aoffset / 4);
                Gl::vertex_attrib_pointer(location, attribute.components, attribute.type_, attribute.normalized, self.mesh.vertex_size, Some(&self.buffer as &dyn Buffer));
            } else {
                self.byte_buffer.set_position(aoffset);
                Gl::vertex_attrib_pointer(location, attribute.components, attribute.type_, attribute.normalized, self.mesh.vertex_size, Some(&self.byte_buffer as &dyn Buffer));
            }
        }

        self.is_bound = true;
    }

    fn unbind(&mut self, shader: &Shader) {
        for attribute in self.mesh.attributes.iter() {
            shader.disable_vertex_attribute(&attribute.alias);
        }
        self.is_bound = false;
    }
}

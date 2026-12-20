// port of: Mindustry-160.8/core/src/mindustry/graphics/ParticleRenderer.java

//! Port notes: Java runs `updateAsync` on `Vars.mainExecutor` when `useAsync`; the port runs it inline on the main thread
//! (same result, the work is just not overlapped with the frame).

use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::vertex_attribute::VertexAttribute;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::vars::Vars;

const MAX_PARTICLES: usize = 100_000;
const MAX_PARTICLES_PER_FRAME: usize = 25_000;
/// time, total lifetime, position xy, velocity xy, sizeFrom, sizeTo, color
const PARTICLE_SIZE: usize = 1 + 1 + 2 + 2 + 1 + 1 + 1;
/// xy, size, color
const PARTICLE_VERTEX_SIZE: usize = 2 + 1 + 1;
const GLOBAL_DRAG: f32 = 0.05;
const CULL_PADDING: f32 = 8.0 * 3.0;

thread_local! {
    static SHADER: RefCell<Option<Shader>> = const { RefCell::new(None) };
}

/// `ParticleRenderer`
pub struct ParticleRenderer {
    data: Vec<f32>,
    count: usize,
    add_buffer: Vec<f32>,
    add_count: usize,
    mesh: Mesh,
    vertex_buffer: Vec<f32>,
    vertex_buffer_length: usize,
}

impl Default for ParticleRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl ParticleRenderer {
    /// `new ParticleRenderer()`
    pub fn new() -> ParticleRenderer {
        let attributes = vec![VertexAttribute::position(), VertexAttribute::new(1, "a_size"), VertexAttribute::color()];
        ParticleRenderer {
            data: vec![0.0; MAX_PARTICLES * PARTICLE_SIZE],
            count: 0,
            add_buffer: vec![0.0; MAX_PARTICLES_PER_FRAME * PARTICLE_SIZE],
            add_count: 0,
            mesh: Mesh::new(false, MAX_PARTICLES as i32, 0, attributes),
            vertex_buffer: vec![0.0; MAX_PARTICLES * PARTICLE_VERTEX_SIZE],
            vertex_buffer_length: 0,
        }
    }

    /// `count()`
    pub fn count(&self) -> i32 {
        self.count as i32
    }

    /// `updateAndRender()`
    pub fn update_and_render(&mut self) {
        if !Vars::state().is_paused() {
            self.update();
        }

        self.render();
    }

    /// `update()`
    pub fn update(&mut self) {
        // append added particles to the queue
        let max_added = (MAX_PARTICLES - self.count).min(self.add_count);
        // if maxAdded is less than addCount, prioritize particles at the end of the array (most recent)
        let add_offset = self.add_count - max_added;

        if max_added > 0 {
            self.data[self.count * PARTICLE_SIZE..(self.count + max_added) * PARTICLE_SIZE]
                .copy_from_slice(&self.add_buffer[add_offset * PARTICLE_SIZE..(add_offset + max_added) * PARTICLE_SIZE]);
        }

        self.count += max_added;
        self.add_count = 0;

        // uses data calculated from previous frame
        self.upload_mesh_data();

        self.update_async();
    }

    fn update_async(&mut self) {
        self.count = Self::update_data(&mut self.data, self.count, Time::get().delta) as usize;
        self.build_vertices();
    }

    /// `render()`
    pub fn render(&mut self) {
        SHADER.with(|s| {
            if s.borrow().is_none() {
                *s.borrow_mut() = Some(Self::make_shader());
            }
            let shader = s.borrow();
            let shader = shader.as_ref().unwrap();

            Gl::enable(Gl::programPointSize);

            shader.bind();
            shader.set_uniform_matrix4("u_mat", &Core::camera().mat);
            shader.set_uniformf("u_scaling", Core::graphics().get_width() as f32 / Core::camera().width);

            self.mesh.render(shader, Gl::points);
        });
    }

    /// `add(float x, float y, float lifetime, float vx, float vy, float sizeFrom, float sizeTo, float color)`
    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, x: f32, y: f32, lifetime: f32, vx: f32, vy: f32, size_from: f32, size_to: f32, color: f32) {
        let camera = Core::camera();
        if self.add_count * PARTICLE_SIZE >= self.add_buffer.len()
            // ignore particles added not in the camera viewport
            // TODO fast-moving offscreen particles won't show up.
            || !Rect::contains_point_static(
                x - camera.width / 2.0 - size_from - CULL_PADDING,
                y - camera.height / 2.0 - size_from - CULL_PADDING,
                camera.width + size_from * 2.0 + CULL_PADDING * 2.0,
                camera.height + size_from * 2.0 + CULL_PADDING * 2.0,
                x,
                y,
            )
        {
            return;
        }

        let i = self.add_count * PARTICLE_SIZE;
        let buf = &mut self.add_buffer;
        buf[i] = 0.0;
        buf[i + 1] = lifetime;
        buf[i + 2] = x;
        buf[i + 3] = y;
        buf[i + 4] = vx;
        buf[i + 5] = vy;
        buf[i + 6] = size_from * 2.0;
        buf[i + 7] = size_to * 2.0;
        buf[i + 8] = color;

        self.add_count += 1;
    }

    fn build_vertices(&mut self) {
        // TODO: cull based on camera viewport
        let count = self.count * PARTICLE_SIZE;
        let data = &self.data;
        let vertices = &mut self.vertex_buffer;

        let mut buffer_index = 0;

        let mut i = 0;
        while i < count {
            let color = data[i + 8]; // TODO: colorTo
            let size = Mathf::lerp(data[i + 6], data[i + 7], Mathf::clamp01(data[i] / data[i + 1]));

            // xy
            vertices[buffer_index] = data[i + 2];
            vertices[buffer_index + 1] = data[i + 3];
            // size
            vertices[buffer_index + 2] = size;
            // color
            vertices[buffer_index + 3] = color;

            buffer_index += PARTICLE_VERTEX_SIZE;
            i += PARTICLE_SIZE;
        }

        self.vertex_buffer_length = buffer_index;
    }

    fn upload_mesh_data(&mut self) {
        let buffer = self.mesh.get_vertices_buffer();

        buffer.set_position(0);
        buffer.set_limit(self.vertex_buffer_length as i32);
        buffer.put_slice_range(&self.vertex_buffer, 0, self.vertex_buffer_length as i32);
        buffer.set_position(0);
    }

    /// `update(float[] data, int count, float delta)`
    pub fn update_data(data: &mut [f32], count: usize, delta: f32) -> i32 {
        let mut head = count * PARTICLE_SIZE;

        let drag_value = (1.0 - GLOBAL_DRAG * delta).max(0.0);

        let mut i = 0isize;
        while (i as usize) < head {
            let u = i as usize;
            data[u] += delta;
            if data[u] >= data[u + 1] {
                if head > PARTICLE_SIZE {
                    // swap head
                    data.copy_within(head - PARTICLE_SIZE..head, u);
                }
                head -= PARTICLE_SIZE;
                i -= PARTICLE_SIZE as isize;
            } else {
                // velocity
                data[u + 2] += data[u + 4] * delta;
                data[u + 3] += data[u + 5] * delta;
                data[u + 4] *= drag_value;
                data[u + 5] *= drag_value;
            }
            i += PARTICLE_SIZE as isize;
        }

        (head / PARTICLE_SIZE) as i32
    }

    fn make_shader() -> Shader {
        Shader::new(
            "uniform mat4 u_mat;
uniform float u_scaling;

attribute vec4 a_position;
attribute float a_size;
attribute vec4 a_color;

varying vec4 v_color;

void main(){
    v_color = a_color;

    gl_Position = u_mat * a_position;
    gl_PointSize = a_size * u_scaling;
}
",
            "varying lowp vec4 v_color;

#define RAD1 0.43
#define RAD2 0.5


void main(){
    vec2 delta = gl_PointCoord - vec2(0.5);
    gl_FragColor = vec4(v_color.rgb, v_color.a * (1.0-smoothstep(RAD1*RAD1, RAD2*RAD2, delta.x * delta.x + delta.y * delta.y)));
}
",
        )
    }
}

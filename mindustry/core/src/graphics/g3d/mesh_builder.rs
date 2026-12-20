// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/MeshBuilder.java

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::vertex_attribute::VertexAttribute;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_ext_g3d::math::geom::icosphere::Icosphere;

use crate::graphics::g3d::hex_mesher::HexMesher;
use crate::graphics::g3d::planet_grid::PlanetGrid;

/// `packNormals`: only GL30 supports GL_INT_2_10_10_10_REV
fn pack_normals_enabled() -> bool {
    Core::gl30().is_some() && (Core::app().is_mobile() || Core::graphics().get_gl_version().at_least(3, 3))
}

/// `MeshBuilder`
pub struct MeshBuilder;

impl MeshBuilder {
    /// Note that the resulting icosphere does not have normals or a color.
    /// `buildIcosphere(int divisions, float radius)`
    pub fn build_icosphere(divisions: i32, radius: f32) -> Mesh {
        let mut result = Icosphere::create(divisions);

        let mut mesh = Self::begin_full(result.vertices.size / 3, result.indices.size, false, false, false);

        if result.vertices.size >= 65535 {
            panic!("RuntimeException: Due to index size limits, only meshes with a maximum of 65535 vertices are supported. If you want more than that, make your own non-indexed mesh builder.");
        }

        for i in 0..result.vertices.size as usize {
            result.vertices.items[i] *= radius;
        }

        mesh.get_vertices_buffer().put_slice_range(&result.vertices.items, 0, result.vertices.size);

        let indices: Vec<i16> = (0..result.indices.size as usize).map(|i| result.indices.items[i] as i16).collect();

        mesh.get_indices_buffer().put_slice(&indices);

        Self::end(mesh)
    }

    /// `buildPlanetGrid(PlanetGrid grid, Color color, float scale)`
    pub fn build_planet_grid(grid: &PlanetGrid, color: &Color, scale: f32) -> Mesh {
        let mut mesh = Self::begin(grid.tiles.len() as i32 * 12, 0, false, false);

        let col = color.to_float_bits();
        let mut floats = [0f32; 8];

        for tile in grid.tiles.iter() {
            let c = &tile.corners;

            for i in 0..c.len() {
                let v1 = &grid.corners[c[i] as usize].v;
                let v2 = &grid.corners[c[(i + 1) % c.len()] as usize].v;

                floats[0] = v1.x * scale;
                floats[1] = v1.y * scale;
                floats[2] = v1.z * scale;
                floats[3] = col;

                floats[4] = v2.x * scale;
                floats[5] = v2.y * scale;
                floats[6] = v2.z * scale;
                floats[7] = col;

                mesh.get_vertices_buffer().put_slice(&floats);
            }
        }

        Self::end(mesh)
    }

    /// `buildHex(Color color, int divisions, float radius)`
    pub fn build_hex_color(color: &Color, divisions: i32, radius: f32) -> Mesh {
        struct Flat(Color);
        impl HexMesher for Flat {
            fn get_color(&self, _position: &Vec3, out: &mut Color) {
                out.set_color(&self.0);
            }
        }
        Self::build_hex(&Flat(*color), divisions, radius, 0.0)
    }

    /// `buildHex(HexMesher mesher, int divisions, float radius, float intensity)`
    pub fn build_hex(mesher: &dyn HexMesher, divisions: i32, radius: f32, intensity: f32) -> Mesh {
        let pack_normals = pack_normals_enabled();
        let grid = PlanetGrid::create(divisions);

        // this is NOT thread safe, but in practice, it should never cause a problem
        mesher.reset_seed();

        let emit = mesher.is_emissive();

        let indexed = (grid.tiles.len() as i32) * 6 < 65535;

        let mut mesh = Self::begin(
            if indexed { grid.tiles.len() as i32 * 6 } else { grid.tiles.len() as i32 * 12 },
            if indexed { grid.tiles.len() as i32 * 4 * 3 } else { 0 },
            true,
            emit,
        );

        // cache heights in an array to prevent redundant calls to getHeight
        let heights: Vec<f32> = grid.corners.iter().map(|c| (1.0 + mesher.get_height(&c.v) * intensity) * radius).collect();
        let mut position: i32 = 0;

        let mut shorts = [0i16; 12];
        let mut floats = vec![0f32; 3 + if pack_normals { 1 } else { 3 } + 1 + if emit { 1 } else { 0 }];
        let mut nor = Vec3::default();

        let mut tmp_col = Color::default();

        for tile in grid.tiles.iter() {
            if mesher.skip(&tile.v) {
                continue;
            }

            let c: Vec<&crate::graphics::g3d::planet_grid::Corner> = tile.corners.iter().map(|i| &grid.corners[*i as usize]).collect();

            let (h1, h2, h3) = (heights[c[0].id as usize], heights[c[2].id as usize], heights[c[4].id as usize]);

            let (v1, v2, v3) = (&c[0].v, &c[2].v, &c[4].v);

            Self::normal9(v1.x * h1, v1.y * h1, v1.z * h1, v2.x * h2, v2.y * h2, v2.z * h2, v3.x * h3, v3.y * h3, v3.z * h3, &mut nor);

            tmp_col.set(1.0, 1.0, 1.0, 1.0);
            mesher.get_color(&tile.v, &mut tmp_col);
            let color = tmp_col.to_float_bits();

            let mut emissive = 0.0;

            if emit {
                tmp_col.set(0.0, 0.0, 0.0, 0.0);
                mesher.get_emissive_color(&tile.v, &mut tmp_col);
                emissive = tmp_col.to_float_bits();
            }

            if indexed {
                for corner in &c {
                    let height = heights[corner.id as usize];

                    Self::vert(&mut mesh, &mut floats, pack_normals, corner.v.x * height, corner.v.y * height, corner.v.z * height, &nor, color, emissive);
                }

                let p = position as i16; // `(short)` casts wrap
                shorts[0] = p;
                shorts[1] = p.wrapping_add(1);
                shorts[2] = p.wrapping_add(2);

                shorts[3] = p;
                shorts[4] = p.wrapping_add(2);
                shorts[5] = p.wrapping_add(3);

                shorts[6] = p;
                shorts[7] = p.wrapping_add(3);
                shorts[8] = p.wrapping_add(4);

                if c.len() > 5 {
                    shorts[9] = p;
                    shorts[10] = p.wrapping_add(4);
                    shorts[11] = p.wrapping_add(5);
                }

                mesh.get_indices_buffer().put_slice_range(&shorts, 0, if c.len() > 5 { 12 } else { 9 });

                position += c.len() as i32;
            } else {
                let h = |i: usize| heights[c[i].id as usize];
                let mut tri = |a: usize, b: usize, cc: usize| {
                    Self::verts(&mut mesh, &mut floats, pack_normals, &c[a].v, h(a), &c[b].v, h(b), &c[cc].v, h(cc), &nor, color, emissive);
                };
                tri(0, 1, 2);
                tri(0, 2, 3);
                tri(0, 3, 4);

                if c.len() > 5 {
                    tri(0, 4, 5);
                }
            }
        }

        Self::end(mesh)
    }

    fn begin(vertices: i32, indices: i32, normal: bool, emissive: bool) -> Mesh {
        Self::begin_full(vertices, indices, normal, emissive, true)
    }

    fn begin_full(vertices: i32, indices: i32, normal: bool, emissive: bool, color: bool) -> Mesh {
        let mut attributes = vec![VertexAttribute::position3()];

        if normal {
            // only GL30 supports GL_INT_2_10_10_10_REV
            attributes.push(if pack_normals_enabled() { VertexAttribute::packed_normal() } else { VertexAttribute::normal() });
        }

        if color {
            attributes.push(VertexAttribute::color());
        }

        if emissive {
            attributes.push(VertexAttribute::new_typed(4, arc_core::graphics::gl_class::Gl::unsignedByte, true, "a_emissive"));
        }

        let mut mesh = Mesh::new(true, vertices, indices, attributes);

        let cap = mesh.get_vertices_buffer().capacity();
        mesh.get_vertices_buffer().set_limit(cap);
        mesh.get_vertices_buffer().set_position(0);

        if indices > 0 {
            let mut ib = mesh.get_indices_buffer();
            let cap = ib.capacity();
            ib.set_limit(cap);
            ib.set_position(0);
        }

        mesh
    }

    fn end(mut mesh: Mesh) -> Mesh {
        let pos = mesh.get_vertices_buffer().position();
        mesh.get_vertices_buffer().set_limit(pos);
        if mesh.get_num_indices() > 0 {
            let mut ib = mesh.get_indices_buffer();
            let pos = ib.position();
            ib.set_limit(pos);
        }

        mesh
    }

    #[allow(clippy::too_many_arguments)]
    fn normal9(v1x: f32, v1y: f32, v1z: f32, v2x: f32, v2y: f32, v2z: f32, v3x: f32, v3y: f32, v3z: f32, out: &mut Vec3) {
        let (x, y, z) = (v2x - v1x, v2y - v1y, v2z - v1z);
        let (vx, vy, vz) = (v3x - v1x, v3y - v1y, v3z - v1z);

        let (cx, cy, cz) = (y * vz - z * vy, z * vx - x * vz, x * vy - y * vx);

        out.set_xyz(cx, cy, cz);
        out.nor();
    }

    #[allow(clippy::too_many_arguments)]
    fn verts(mesh: &mut Mesh, floats: &mut [f32], pack: bool, a: &Vec3, h1: f32, b: &Vec3, h2: f32, c: &Vec3, h3: f32, normal: &Vec3, color: f32, emissive: f32) {
        Self::vert(mesh, floats, pack, a.x * h1, a.y * h1, a.z * h1, normal, color, emissive);
        Self::vert(mesh, floats, pack, b.x * h2, b.y * h2, b.z * h2, normal, color, emissive);
        Self::vert(mesh, floats, pack, c.x * h3, c.y * h3, c.z * h3, normal, color, emissive);
    }

    #[allow(clippy::too_many_arguments)]
    fn vert(mesh: &mut Mesh, floats: &mut [f32], pack: bool, x: f32, y: f32, z: f32, normal: &Vec3, color: f32, emissive: f32) {
        floats[0] = x;
        floats[1] = y;
        floats[2] = z;

        if pack {
            floats[3] = Self::pack_normals(normal.x, normal.y, normal.z);

            floats[4] = color;
            if floats.len() > 5 {
                floats[5] = emissive;
            }
        } else {
            floats[3] = normal.x;
            floats[4] = normal.y;
            floats[5] = normal.z;

            floats[6] = color;
            if floats.len() > 7 {
                floats[7] = emissive;
            }
        }

        mesh.get_vertices_buffer().put_slice(floats);
    }

    /// `packNormals(float x, float y, float z)`
    fn pack_normals(x: f32, y: f32, z: f32) -> f32 {
        let xs: i32 = if x < -1.0 / 512.0 { 1 } else { 0 };
        let ys: i32 = if y < -1.0 / 512.0 { 1 } else { 0 };
        let zs: i32 = if z < -1.0 / 512.0 { 1 } else { 0 };

        let vi: i32 = zs << 29
            | (((z * 511.0 + (zs << 9) as f32) as i32) & 511) << 20
            | ys << 19
            | (((y * 511.0 + (ys << 9) as f32) as i32) & 511) << 10
            | xs << 9
            | (((x * 511.0 + (xs << 9) as f32) as i32) & 511);
        f32::from_bits(vi as u32)
    }
}

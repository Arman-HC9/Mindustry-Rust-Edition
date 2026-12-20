//! Mesh / vertex and index data bookkeeping (no GL: the vertex-buffer-object path with the mock defaults).
use arc_core::graphics::gl::sprite_indices::SpriteIndices;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::vertex_attribute::VertexAttribute;

#[test]
fn mesh_vertices_and_indices() {
    let mut mesh = Mesh::new(false, 4, 6, vec![VertexAttribute::position(), VertexAttribute::color(), VertexAttribute::tex_coords()]);
    assert_eq!(mesh.get_vertex_size(), 2 * 4 + 4 + 2 * 4);
    assert_eq!(mesh.get_max_vertices(), 4);
    assert_eq!(mesh.get_max_indices(), 6);
    let v: Vec<f32> = (0..20).map(|i| i as f32).collect();
    mesh.set_vertices(&v);
    assert_eq!(mesh.get_num_vertices(), 4);
    mesh.update_vertices(5, &[100.0, 101.0]);
    let buf = mesh.get_vertices_buffer();
    assert_eq!((buf.get_at(4), buf.get_at(5), buf.get_at(6), buf.get_at(7)), (4.0, 100.0, 101.0, 7.0));
    mesh.set_indices(&[0, 1, 2, 2, 3, 0]);
    assert_eq!(mesh.get_num_indices(), 6);
    let mut out = [0i16; 4];
    mesh.get_indices_range(2, 4, &mut out, 0);
    assert_eq!(out, [2, 2, 3, 0]);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mesh.get_indices_range(5, 4, &mut [0i16; 8], 0)));
    assert!(r.is_err());
}

#[test]
fn sprite_indices_quads() {
    let data = SpriteIndices::get();
    let mut d = data.borrow_mut();
    assert_eq!(d.size(), 8192 * 2 * 6);
    let b = d.buffer();
    let first: Vec<i16> = (0..12).map(|i| b.get_at(i)).collect();
    assert_eq!(first, vec![0, 1, 2, 2, 3, 0, 4, 5, 6, 6, 7, 4]);
}

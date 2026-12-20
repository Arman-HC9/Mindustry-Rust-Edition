// port of: Arc-160.8/arc-core/test/math/IntersectorTest.java
//! (The Java class only defines a helper; it has no test methods.)
use arc_core::math::mathf::Mathf;

/// Compares two triangles for equality. Triangles must have the same winding, but may begin with different vertex. Values are
/// epsilon compared, with default tolerance. Triangles are assumed to be valid triangles - no duplicate vertices.
#[allow(dead_code)]
fn triangle_equals(base: &[f32], base_offset: usize, stride: usize, comp: &[f32]) -> bool {
    assert!(stride >= 3);
    assert!(base.len() - base_offset >= 9);
    assert_eq!(9, comp.len());

    let mut offset = None;
    // Find first comp vertex in base triangle
    for i in 0..3 {
        let b = base_offset + i * stride;
        if Mathf::equal(base[b], comp[0]) && Mathf::equal(base[b + 1], comp[1]) && Mathf::equal(base[b + 2], comp[2]) {
            offset = Some(i);
            break;
        }
    }
    let offset = offset.expect("Triangles do not have common first vertex.");
    // Compare vertices
    for i in 0..3 {
        let b = base_offset + ((offset + i) * stride) % (3 * stride);
        let c = i * stride;
        if !Mathf::equal(base[b], comp[c]) || !Mathf::equal(base[b + 1], comp[c + 1]) || !Mathf::equal(base[b + 2], comp[c + 2]) {
            return false;
        }
    }
    true
}

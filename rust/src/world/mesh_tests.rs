use crate::prelude::*;

/// Every triangle has to turn counterclockwise seen from the side its normal points to, or the
/// GPU hides it.
pub fn faces_out(m: &Mesh) -> bool {
    for t in 0..m.indices.len() / 3 {
        let a = (m.indices[t * 3] as usize) * VERTEX_FLOATS;
        let p = corner_at(m, a);
        let q = corner_at(m, (m.indices[t * 3 + 1] as usize) * VERTEX_FLOATS);
        let r = corner_at(m, (m.indices[t * 3 + 2] as usize) * VERTEX_FLOATS);
        let n = v3(m.vertices[a + 3], m.vertices[a + 4], m.vertices[a + 5]);
        if q.sub(p).cross(r.sub(p)).dot(n) < -0.000001 {
            return false;
        }
    }
    true
}

pub fn corner_at(m: &Mesh, i: usize) -> Vec3 {
    v3(m.vertices[i], m.vertices[i + 1], m.vertices[i + 2])
}

#[test]
fn every_primitive_faces_outwards() {
    let turned = placed(v3(3.0, 1.0, -2.0), v3(20.0, 130.0, 10.0));
    let mut case = Mesh::default();
    case.block(turned, v3(2.5, 1.0, 0.3), v3(0.1, 0.2, 0.3), WHITE, PAINT, v3(0.0, 45.0, 0.0));
    assert!(faces_out(&case) && case.indices.len() > 36);
    let mut panel = Mesh::default();
    panel.panel(turned, 1.0, 2.0, POSTER);
    assert!(faces_out(&panel));
    let mut leaf = Mesh::default();
    leaf.leaf(turned, 0.5, 0.2, 0.1, GREEN);
    assert!(faces_out(&leaf));
    let mut cone = Mesh::default();
    cone.lathe(turned, &[(1.0, 0.0), (0.1, 1.0)], 7, GREEN, PAINT);
    assert!(faces_out(&cone));
}

#[test]
fn the_box_around_a_mesh_is_right_and_the_texture_repeats_by_the_metre() {
    let mut m = Mesh::default();
    m.block(Transform::IDENTITY, v3(4.0, 2.0, 1.0), v3(10.0, 1.0, 0.0), WHITE, CARPET, Vec3::ZERO);
    assert!(m.lo == v3(8.0, 0.0, -0.5) && m.hi == v3(12.0, 2.0, 0.5));
    let mut widest: f32 = 0.0;
    for i in 0..m.vertex_count() {
        widest = widest.max(m.vertices[i * VERTEX_FLOATS + 6]);
    }
    assert!(widest == 1.0);
}

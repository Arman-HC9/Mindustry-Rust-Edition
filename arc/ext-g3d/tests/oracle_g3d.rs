//! Oracle for the g3d extension (golden: oracle/golden/G3DOracle.txt).
use arc_core::math::geom::bounding_box::BoundingBox;
use arc_core::math::geom::vec3::Vec3;
use arc_core::rt::java::{double_to_string, float_to_string as f};
use arc_ext_g3d::graphics::g3d::camera3_d::Camera3D;
use arc_ext_g3d::math::geom::icosphere::Icosphere;
use arc_ext_g3d::math::geom::intersector3_d::{Intersector3D, SplitTriangle};
use arc_ext_g3d::math::geom::mat3_d::Mat3D;
use arc_ext_g3d::math::geom::plane::Plane;
use arc_ext_g3d::math::geom::quat::Quat;
use arc_ext_g3d::math::geom::ray::Ray;
use arc_ext_g3d::math::geom::segment::Segment;
use arc_ext_g3d::math::geom::sphere::Sphere;

const GOLDEN: &str = include_str!("../../../oracle/golden/G3DOracle.txt");

fn m(m: &Mat3D) -> String {
    m.val.iter().map(|x| f(*x) + ",").collect()
}

fn q(q: &Quat) -> String {
    format!("{},{},{},{}", f(q.x), f(q.y), f(q.z), f(q.w))
}

fn v(v: &Vec3) -> String {
    format!("{},{},{}", f(v.x), f(v.y), f(v.z))
}

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[test]
fn g3d_matches_java() {
    let mut out: Vec<String> = Vec::new();
    let mut p = |label: &str, values: Vec<String>| {
        let mut s = label.to_string();
        for x in values {
            s.push(' ');
            s.push_str(&x);
        }
        out.push(s);
    };

    let mut a = Quat::default();
    a.set_euler_angles(30.0, 45.0, 60.0);
    p("euler", vec![q(&a), f(a.get_yaw()), f(a.get_pitch()), f(a.get_roll()), a.get_gimbal_pole().to_string()]);
    let b = Quat::from_axis(&v3(1.0, 2.0, 3.0), 77.0);
    p("axis", vec![q(&b), f(b.len()), f(b.get_angle())]);
    let mut s = a;
    s.slerp(&b, 0.3);
    p("slerp", vec![q(&s)]);
    let mut near = a;
    near.mul(&Quat::from_axis(&v3(0.0, 1.0, 0.0), 2.0));
    let mut sn = a;
    sn.slerp(&near, 0.5);
    p("slerpNear", vec![q(&sn)]);
    let mut e1 = b;
    e1.exp(0.37);
    let mut e2 = Quat::new(0.0001, 0.0, 0.0, 1.0);
    e2.exp(2.0);
    p("exp", vec![q(&e1), q(&e2)]);
    let mut axis = Vec3::default();
    let ang = b.cpy().get_axis_angle(&mut axis);
    p("axisAngle", vec![f(ang), v(&axis)]);
    let (mut swing, mut twist) = (Quat::default(), Quat::default());
    a.get_swing_twist(0.0, 1.0, 0.0, &mut swing, &mut twist);
    p("swingTwist", vec![q(&swing), q(&twist), f(a.get_angle_around(0.0, 1.0, 0.0)), f(a.get_angle_around_vec(&v3(1.0, 0.0, 0.0)))]);
    let mut c = Quat::default();
    c.set_from_cross_vec(&v3(1.0, 0.0, 0.0), &v3(0.0, 0.6, 0.8));
    p("cross", vec![q(&c)]);
    let mut tv = v3(1.0, 2.0, 3.0);
    a.transform(&mut tv);
    p("transform", vec![v(&tv)]);
    let mut ml = a;
    ml.mul_left(&b);
    let mut mn = a;
    mn.mul(&b).nor();
    p("mulLeft", vec![q(&ml), q(&mn)]);
    let mut sa = Quat::default();
    sa.slerp_all(&[a, b, s]);
    let mut sw = Quat::default();
    sw.slerp_weighted(&[a, b], &[0.25, 0.75]);
    p("slerpAll", vec![q(&sa), q(&sw)]);
    p("hash", vec![a.java_hash_code().to_string(), (a == a.cpy()).to_string(), f(a.dot(&b)), a.is_identity().to_string(), Quat::default().is_identity_tol(0.1).to_string()]);

    let mat = Mat3D::from_trs(&v3(1.0, 2.0, 3.0), &a, &v3(2.0, 0.5, 1.5));
    p("trs", vec![m(&mat)]);
    p("det", vec![f(mat.det()), f(mat.det3x3())]);
    let mut inv = mat;
    inv.inv();
    p("inv", vec![m(&inv)]);
    p("mul", vec![m(mat.cpy().mul(&inv)), m(mat.cpy().mul_left(&inv))]);
    p("tra", vec![m(mat.cpy().tra())]);
    let mut sc = Vec3::default();
    mat.get_scale(&mut sc);
    p("scale", vec![v(&sc), f(mat.get_scale_x()), f(mat.get_scale_y()), f(mat.get_scale_z())]);
    let (mut r1, mut r2) = (Quat::default(), Quat::default());
    mat.get_rotation_norm(&mut r1, true);
    Mat3D::from_quat(&a).get_rotation(&mut r2);
    p("rotation", vec![q(&r1), q(&r2)]);
    p("proj", vec![m(Mat3D::new().set_to_projection(0.1, 100.0, 67.0, 1.6)), m(Mat3D::new().set_to_projection_bounds(-1.0, 2.0, -3.0, 4.0, 0.5, 50.0))]);
    p("ortho", vec![m(Mat3D::new().set_to_ortho2d(10.0, 20.0, 300.0, 200.0)), m(Mat3D::new().set_to_ortho(-5.0, 5.0, -3.0, 3.0, -1.0, 10.0))]);
    p("lookAt", vec![m(Mat3D::new().set_to_look_at_target(&v3(1.0, 2.0, 3.0), &v3(-1.0, 0.5, 2.0), &v3(0.0, 1.0, 0.0)))]);
    p("world", vec![m(Mat3D::new().set_to_world(&v3(1.0, 2.0, 3.0), &v3(0.0, 0.0, -1.0), &v3(0.0, 1.0, 0.0)))]);
    p("rot", vec![m(Mat3D::new().set_to_rotation(&v3(1.0, 1.0, 0.0), 33.0)), m(Mat3D::new().set_to_rotation_between(&v3(1.0, 0.0, 0.0), &v3(0.0, 1.0, 0.0)))]);
    p("euler3", vec![m(Mat3D::new().set_from_euler_angles(10.0, 20.0, 30.0))]);
    let mut chain = Mat3D::new();
    chain.translate_xyz(1.0, 2.0, 3.0).rotate_xyz(0.0, 1.0, 0.0, 45.0).rotate_rad(&v3(1.0, 0.0, 0.0), 0.3).scale_xyz(2.0, 3.0, 4.0).trn_xyz(0.5, 0.0, 0.0);
    p("chain", vec![m(&chain)]);
    p("normal", vec![m(chain.cpy().to_normal_matrix())]);
    p(
        "avg",
        vec![m(mat.cpy().avg(&chain, 0.3)), m(Mat3D::new().avg_all(&[mat, chain, inv])), m(Mat3D::new().avg_weighted(&[mat, chain], &[0.4, 0.6]))],
    );
    p("lerp", vec![m(mat.cpy().lerp(&chain, 0.25)), mat.has_rotation_or_scaling().to_string(), Mat3D::new().has_rotation_or_scaling().to_string()]);
    let mut pv = v3(1.0, 2.0, 3.0);
    Mat3D::prj(&mut pv, Mat3D::new().set_to_projection(0.1, 100.0, 67.0, 1.6));
    let mut rv = v3(1.0, 2.0, 3.0);
    Mat3D::rot(&mut rv, &mat);
    let mut uv = v3(1.0, 2.0, 3.0);
    Mat3D::unrotate(&mut uv, &mat);
    let mut tv2 = v3(1.0, 2.0, 3.0);
    Mat3D::untransform(&mut tv2, &mat);
    p("prjVec", vec![v(&pv), v(&rv), v(&uv), v(&tv2)]);
    let mut vecs = [1.0, 2.0, 3.0, 9.0, 4.0, 5.0, 6.0, 9.0];
    Mat3D::prj_values_stride(&mat.val, &mut vecs, 0, 2, 4);
    let mut one = [1.0, 2.0, 3.0];
    Mat3D::mul_vec(&mat.val, &mut one);
    p("arrays", [vecs[0], vecs[1], vecs[2], vecs[4], vecs[5], vecs[6], one[0], one[1], one[2]].iter().map(|x| f(*x)).collect());
    p("toString", vec![mat.to_string().replace('\n', "/")]);

    let mut cam = Camera3D::new();
    cam.resize(800.0, 600.0);
    cam.position = v3(3.0, 4.0, 10.0);
    cam.look_at_xyz(0.0, 0.0, 0.0);
    cam.update();
    p("cam", vec![v(&cam.direction), v(&cam.up), m(&cam.combined)]);
    let mut pr = v3(1.0, 1.0, 1.0);
    cam.project_viewport(&mut pr, 0.0, 0.0, 800.0, 600.0);
    let mut un = v3(400.0, 300.0, 0.5);
    cam.unproject_viewport(&mut un, 0.0, 0.0, 800.0, 600.0);
    p("project", vec![v(&pr), v(&un)]);
    let pick = cam.get_pick_ray_viewport(100.0, 200.0, 0.0, 0.0, 800.0, 600.0).to_string();
    p("pick", vec![pick]);
    let fr = &cam.frustum;
    p(
        "frustum",
        vec![
            fr.contains_point_xyz(0.0, 0.0, 0.0).to_string(),
            fr.contains_point_xyz(100.0, 0.0, 0.0).to_string(),
            fr.contains_sphere(&v3(5.0, 0.0, 0.0), 1.0).to_string(),
            fr.contains_bounds_xyz(0.0, 0.0, 0.0, 1.0, 1.0, 1.0).to_string(),
            fr.contains_bounds(&BoundingBox::from_min_max(&v3(50.0, 50.0, 50.0), &v3(60.0, 60.0, 60.0))).to_string(),
            fr.contains_sphere_without_near_far_xyz(0.0, 0.0, -200.0, 1.0).to_string(),
        ],
    );
    for pl in &cam.frustum.planes {
        p("plane", vec![pl.to_string()]);
    }
    cam.perspective = false;
    cam.update();
    p("ortho", vec![m(&cam.combined)]);

    let mesh = Icosphere::create(2);
    let mut sum = 0.0f64;
    for i in 0..mesh.vertices.size {
        sum += (mesh.vertices.get(i) * (i % 7 + 1) as f32) as f64;
    }
    let mut isum = 0i64;
    for i in 0..mesh.indices.size {
        isum += mesh.indices.get(i) as i64 * (i % 5 + 1) as i64;
    }
    p(
        "ico",
        vec![
            mesh.vertices.size.to_string(),
            mesh.indices.size.to_string(),
            double_to_string(sum),
            isum.to_string(),
            f(mesh.vertices.get(100)),
            f(mesh.vertices.get(mesh.vertices.size - 1)),
        ],
    );

    let ray = Ray::from(&v3(0.0, 5.0, 0.0), &v3(0.1, -1.0, 0.05));
    let ground = Plane::from_normal_d(&v3(0.0, 1.0, 0.0), 0.0);
    let mut hit = Vec3::default();
    let r = Intersector3D::intersect_ray_plane(&ray, &ground, Some(&mut hit));
    p("rayPlane", vec![r.to_string(), v(&hit)]);
    let t = Intersector3D::intersect_line_plane(0.0, 5.0, 0.0, 1.0, -5.0, 2.0, &ground, Some(&mut hit));
    p("linePlane", vec![f(t), v(&hit)]);
    let r = Intersector3D::intersect_ray_triangle(&ray, &v3(-1.0, 0.0, -1.0), &v3(2.0, 0.0, -1.0), &v3(0.0, 0.0, 2.0), Some(&mut hit));
    p("rayTri", vec![r.to_string(), v(&hit)]);
    let r = Intersector3D::intersect_ray_sphere(&ray, &v3(0.3, 2.0, 0.0), 1.5, Some(&mut hit));
    p("raySphere", vec![r.to_string(), v(&hit)]);
    let bx = BoundingBox::from_min_max(&v3(-1.0, 0.0, -1.0), &v3(1.0, 1.0, 1.0));
    let r = Intersector3D::intersect_ray_bounds(&ray, &bx, Some(&mut hit));
    p(
        "rayBounds",
        vec![
            r.to_string(),
            v(&hit),
            Intersector3D::intersect_ray_bounds_fast(&ray, &bx).to_string(),
            Intersector3D::intersect_ray_bounds_fast(&Ray::from(&v3(5.0, 5.0, 5.0), &v3(1.0, 0.0, 0.0)), &bx).to_string(),
        ],
    );
    let r = Intersector3D::intersect_segment_plane(&v3(0.0, 2.0, 0.0), &v3(1.0, -2.0, 1.0), &ground, &mut hit);
    p("segPlane", vec![r.to_string(), v(&hit)]);
    let tris = [-1.0, 0.0, -1.0, 2.0, 0.0, -1.0, 0.0, 0.0, 2.0, -1.0, 1.0, -1.0, 2.0, 1.0, -1.0, 0.0, 1.0, 2.0, -5.0, 0.0, -5.0, 5.0, 0.0, -5.0, 0.0, 0.0, 5.0];
    let r = Intersector3D::intersect_ray_triangles(&ray, &tris, Some(&mut hit));
    p("rayTris", vec![r.to_string(), v(&hit)]);
    let r = Intersector3D::intersect_ray_triangles_indexed(&ray, &tris, &[0, 1, 2, 3, 4, 5], 3, Some(&mut hit));
    p("rayTrisIdx", vec![r.to_string(), v(&hit)]);
    let r = Intersector3D::intersect_ray_triangles_vec(&ray, &[v3(-1.0, 0.0, -1.0), v3(2.0, 0.0, -1.0), v3(0.0, 0.0, 2.0)], Some(&mut hit));
    p("rayTrisSeq", vec![r.to_string(), v(&hit)]);
    let mut split = SplitTriangle::new(5);
    Intersector3D::split_triangle(&[-1.0, -1.0, 0.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 1.0, 0.0, 3.0, 0.0, 1.0, 0.0], &ground, &mut split);
    p("split", vec![split.to_string()]);
    Intersector3D::split_triangle(&[-1.0, 1.0, 0.0, 0.0, 0.0, 2.0, -1.0, 0.0, 1.0, 1.0, 0.0, 3.0, 0.0, 1.0, 0.0], &ground, &mut split);
    p("split2", vec![split.to_string()]);
    let mut pv = v3(3.0, 4.0, 5.0);
    ground.project(&mut pv);
    p(
        "planeTest",
        vec![
            ground.test_point(&v3(0.0, -1.0, 0.0)).name().to_string(),
            f(ground.distance(&v3(3.0, 4.0, 5.0))),
            v(&pv),
            Plane::from_points(&v3(1.0, 2.0, 3.0), &v3(3.0, 1.0, 0.0), &v3(0.0, 0.0, 1.0)).to_string(),
        ],
    );
    let sp = Sphere::new(&v3(1.0, 2.0, 3.0), 4.0);
    p(
        "sphere",
        vec![f(sp.volume()), f(sp.surface_area()), sp.java_hash_code().to_string(), sp.overlaps(&Sphere::new(&v3(8.0, 2.0, 3.0), 3.1)).to_string()],
    );
    let seg = Segment::new(&v3(1.0, 2.0, 3.0), &v3(4.0, 6.0, 3.0));
    p(
        "segment",
        vec![
            f(seg.len()),
            f(seg.len2()),
            seg.java_hash_code().to_string(),
            ray.java_hash_code().to_string(),
            Ray::from(&Vec3::default(), &v3(1.0, 1.0, 1.0)).to_string(),
        ],
    );

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}

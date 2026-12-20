//! Differential test against Java (golden: oracle/golden/GeomOracle.txt).
use std::rc::Rc;

use arc_core::math::cumulative_distribution::CumulativeDistribution;
use arc_core::math::delaunay_triangulator::DelaunayTriangulator;
use arc_core::math::ear_clipping_triangulator::EarClippingTriangulator;
use arc_core::math::extrapolator::Extrapolator;
use arc_core::math::float_counter::FloatCounter;
use arc_core::math::geom::b_spline::BSpline;
use arc_core::math::geom::bezier::Bezier;
use arc_core::math::geom::bounding_box::BoundingBox;
use arc_core::math::geom::bresenham2::Bresenham2;
use arc_core::math::geom::catmull_rom_spline::CatmullRomSpline;
use arc_core::math::geom::circle::Circle;
use arc_core::math::geom::convex_hull::ConvexHull;
use arc_core::math::geom::ellipse::Ellipse;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::int_quad_tree::IntQuadTree;
use arc_core::math::geom::intersector::{Intersector, MinimumTranslationVector};
use arc_core::math::geom::path::Path;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::point3::Point3;
use arc_core::math::geom::polygon::Polygon;
use arc_core::math::geom::polyline::Polyline;
use arc_core::math::geom::quad_tree::{QuadTree, QuadTreeObject};
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::shape2_d::Shape2D;
use arc_core::math::geom::spring1_d::Spring1D;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::linear_regression::LinearRegression;
use arc_core::math::rand::Rand;
use arc_core::math::windowed_mean::WindowedMean;
use arc_core::rt::java::{JavaHash, double_to_string, float_to_string as fs};
use arc_core::struct_::float_seq::FloatSeq;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::seq::Seq;
use arc_core::struct_::short_seq::ShortSeq;

fn fa(a: &[f32], n: usize) -> String {
    format!("[{}]", a[..n].iter().map(|f| fs(*f)).collect::<Vec<_>>().join(","))
}

fn sa(a: &[i16], n: usize) -> String {
    format!("[{}]", a[..n].iter().map(|f| f.to_string()).collect::<Vec<_>>().join(","))
}

fn opt(v: Option<Vec2>) -> String {
    v.map_or("null".into(), |v| v.to_string())
}

#[derive(Clone, PartialEq)]
struct Box_ {
    id: i32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl QuadTreeObject for Box_ {
    fn hitbox(&self, out: &mut Rect) {
        out.set(self.x, self.y, self.w, self.h);
    }
}

fn run() -> Vec<String> {
    let mut out = Vec::new();
    let mut r = Rand::with_seed(1234);

    // Point2
    let mut ps = String::from("point2");
    for (x, y) in [(0, 0), (5, -3), (-1, -1), (32767, -32768), (40000, 70000), (-12, 900)] {
        let packed = Point2::pack(x, y);
        let u = Point2::unpack(packed);
        ps += &format!(" {packed}{u}{}/{}#{}", Point2::x_of(packed), Point2::y_of(packed), u.java_hash());
    }
    let rp = Point2::new(3, 7);
    ps += &format!(
        " rot {}{}{} {} {}",
        *rp.cpy().rotate(1),
        *rp.cpy().rotate(-3),
        *rp.cpy().rotate(6),
        fs(rp.dst_xy(-2, 4)),
        Point3::new(1, -2, 3).java_hash()
    );
    out.push(ps);

    // Rect
    let a = Rect::new(1.5, -2.0, 10.0, 4.25);
    let b = Rect::new(5.0, 0.0, 3.0, 30.0);
    out.push(format!(
        "rect {} {} {} {} {} {} {} {} {} {} {} {} {}",
        a,
        a.java_hash(),
        *a.clone().merge(&b),
        *a.clone().merge_xy(-7.0, 3.3),
        a.overlaps(&b),
        a.contains_rect(&b),
        *a.clone().fit_inside(&b),
        *a.clone().fit_outside(&b),
        *Rect::default().from_string("[1.0,-2.5,3.75,1.0E10]"),
        *a.clone().grow(3.0).set_center(0.0, 0.0),
        fs(a.get_aspect_ratio()),
        *Rect::new(1.0, 1.0, -3.0, -4.0).normalize(),
        a.contains_circle(&Circle::new(5.0, 0.0, 1.9))
    ));
    let mut ir = Rect::default();
    out.push(format!("intersectRects {} {}", Intersector::intersect_rectangles(&a, &b, &mut ir), ir));

    // Circle / Ellipse
    let c1 = Circle::new(1.0, 2.0, 3.5);
    let c2 = Circle::new(4.0, 2.5, 1.0);
    let el = Ellipse::new(1.0, 1.0, 6.0, 2.5);
    out.push(format!(
        "circle {} {} {} {} {} {} {} {} {} {} {}",
        c1,
        c1.java_hash(),
        c1.overlaps(&c2),
        c1.contains_circle(&c2),
        fs(c1.circumference()),
        fs(c1.area()),
        el.java_hash(),
        fs(el.circumference()),
        fs(el.area()),
        el.contains(3.5, 1.4),
        Intersector::overlaps(&c1, &b)
    ));

    // Geometry
    let poly = [0.0f32, 0.0, 10.0, 0.0, 12.0, 7.5, 5.0, 11.0, -3.0, 6.0];
    let n = poly.len() as i32;
    let cen = *Geometry::polygon_centroid(&poly, 0, n, &mut Vec2::default());
    out.push(format!(
        "geom {} {} {} {} {} {} {} {} {} {} {} {}",
        fs(Geometry::polygon_area(&poly, 0, n)),
        cen,
        Geometry::is_clockwise(&poly, 0, n),
        *Geometry::triangle_circumcenter(0.0, 0.0, 4.0, 1.0, 1.0, 5.0, &mut Vec2::default()),
        fs(Geometry::triangle_circumradius(0.0, 0.0, 4.0, 1.0, 1.0, 5.0)),
        fs(Geometry::triangle_quality(1.0, 2.0, 4.0, 1.0, 1.0, 5.0)),
        fs(Geometry::triangle_area(0.0, 0.0, 4.0, 1.0, 1.0, 5.0)),
        fs(Geometry::lowest_positive_root(1.0, -3.0, 2.0)),
        fs(Geometry::lowest_positive_root(1.0, 1.0, 2.0)),
        Geometry::colinear(0.0, 0.0, 1.0, 1.0, 2.0, 2.0000001),
        *Geometry::quadrilateral_centroid(0.0, 0.0, 4.0, 0.0, 4.0, 3.0, 0.0, 5.0, &mut Vec2::default()),
        fa(&Geometry::reg_poly(5, 3.0), 10)
    ));
    let mut cw = [0.0f32, 0.0, 0.0, 5.0, 5.0, 5.0, 5.0, 0.0];
    Geometry::ensure_ccw(&mut cw);
    out.push(format!(
        "ccw {} {} {} {} {}{}{}{}",
        fa(&cw, 8),
        opt(Geometry::raycast_rect(-5.0, 1.0, 10.0, 2.0, &Rect::new(0.0, 0.0, 4.0, 4.0))),
        opt(Geometry::raycast_rect(-5.0, 10.0, 10.0, 12.0, &Rect::new(0.0, 0.0, 4.0, 4.0))),
        Geometry::overlap(&Rect::new(0.0, 0.0, 4.0, 4.0), &Rect::new(3.0, 1.0, 4.0, 4.0), true),
        Geometry::d4(-1),
        Geometry::d8(9),
        Geometry::d8edge(6),
        Geometry::d4x(5)
    ));
    let mut gs = String::from("circlept");
    Geometry::circle(10, 10, 2, |x, y| gs += &format!(" {x},{y}"));
    Geometry::circle_bounded(1, 1, 5, 5, 2, |x, y| gs += &format!(" {x};{y}"));
    out.push(gs);
    let mut rs = String::from("raycast");
    let hit = Geometry::raycast(0, 0, 7, -3, |x, y| {
        rs += &format!(" {x},{y}");
        x == 5
    });
    out.push(format!("{rs} {hit}"));
    for idx in [1.5f32, 2.0, 3.5] {
        let pc = Geometry::pixel_circle(idx);
        let mut pcs = format!("pixelCircle {}", fs(idx));
        for v in pc {
            pcs += &format!(" {v}");
        }
        out.push(pcs);
    }
    let mut bary = Vec2::default();
    Geometry::to_barycoord(&Vec2::new(1.0, 1.0), &Vec2::new(0.0, 0.0), &Vec2::new(4.0, 0.0), &Vec2::new(0.0, 4.0), &mut bary);
    out.push(format!(
        "bary {} {} {} {}",
        bary,
        Geometry::barycoord_inside_triangle(&bary),
        *Geometry::from_barycoord(&bary, &Vec2::new(0.0, 0.0), &Vec2::new(4.0, 0.0), &Vec2::new(0.0, 4.0), &mut Vec2::default()),
        fs(Geometry::from_barycoord_f(&bary, 1.0, 2.0, 3.0))
    ));
    let mut ls = String::from("iterLine");
    let off = Geometry::iterate_line(0.0, 0.0, 0.0, 10.0, 3.0, 2.0, |x, y| ls += &format!(" {},{}", fs(x), fs(y)));
    out.push(format!("{ls} {}", fs(off)));

    // Intersector
    let mut iv = Vec2::default();
    let s1 = Intersector::intersect_segments_xy(0.0, 0.0, 10.0, 10.0, 0.0, 10.0, 10.0, 0.0, Some(&mut iv));
    let iv1 = iv;
    let s2 = Intersector::intersect_segments_xy(0.0, 0.0, 1.0, 1.0, 5.0, 0.0, 6.0, -2.0, None);
    let s3 = Intersector::intersect_lines_xy(0.0, 0.0, 1.0, 1.0, 5.0, 0.0, 6.0, -2.0, Some(&mut iv));
    out.push(format!(
        "isect {}{} {} {}{} {}{} {} {} {} {} {} {} {} {} {} {} {}",
        s1,
        iv1,
        s2,
        s3,
        iv,
        Intersector::is_in_polygon(&poly, 0, n, 5.0, 5.0),
        Intersector::is_in_polygon(&poly, 0, n, 11.5, 9.0),
        fs(Intersector::distance_segment_point(0.0, 0.0, 10.0, 0.0, 3.0, 4.0)),
        fs(Intersector::distance_segment_point(0.0, 0.0, 10.0, 0.0, -3.0, 4.0)),
        fs(Intersector::distance_line_point(0.0, 0.0, 10.0, 3.0, -3.0, 4.0)),
        Intersector::intersect_segment_circle(&Vec2::new(0.0, 0.0), &Vec2::new(10.0, 0.0), &Vec2::new(5.0, 1.0), 2.0),
        Intersector::is_inside_hexagon(0.0, 0.0, 4.0, 1.0, 1.5),
        Intersector::is_in_regular_polygon(6, 0.0, 0.0, 5.0, 15.0, 4.5, 1.0),
        Intersector::intersect_segment_rectangle(-1.0, -1.0, 2.0, 3.0, &Rect::new(1.0, 1.0, 5.0, 5.0)),
        Intersector::intersect_segment_rectangle_fast(-1.0, -1.0, 2.0, 3.0, 1.0, 1.0, 5.0, 5.0),
        Intersector::point_line_side_xy(0.0, 0.0, 1.0, 1.0, 0.0, 5.0),
        Intersector::is_in_triangle(1.0, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0, 4.0),
        fs(Intersector::intersect_ray_ray(&Vec2::new(0.0, 0.0), &Vec2::new(1.0, 0.0), &Vec2::new(5.0, -5.0), &Vec2::new(0.0, 1.0)))
    ));
    let mut disp = Vec2::default();
    let dd = Intersector::intersect_segment_circle_displace(&Vec2::new(0.0, 0.0), &Vec2::new(10.0, 0.0), &Vec2::new(5.0, 1.0), 2.0, &mut disp);
    let mut mtv = MinimumTranslationVector::default();
    let sq1 = [0.0f32, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0];
    let sq2 = [3.0f32, 1.0, 7.0, 2.0, 6.0, 6.0, 2.5, 5.0];
    let ov = Intersector::overlap_convex_polygons_array(&sq1, &sq2, Some(&mut mtv));
    out.push(format!(
        "isect2 {}{} {}{}{} {} {}",
        fs(dd),
        disp,
        ov,
        mtv.normal,
        fs(mtv.depth),
        Intersector::intersect_polygons(&sq1, &sq2),
        Intersector::intersect_polygons(&sq1, &[10.0, 10.0, 12.0, 10.0, 11.0, 12.0])
    ));
    let pa = Polygon::with_vertices(sq1.to_vec());
    let mut pb = Polygon::with_vertices(sq2.to_vec());
    let mut po = Polygon::new();
    pb.set_rotation(30.0);
    pb.set_origin(4.0, 3.0);
    pb.set_scale(1.5, 0.75);
    pb.translate(0.5, -1.0);
    let clip = Intersector::intersect_polygons_overlap(&pa, &pb, Some(&mut po));
    let pov = fa(po.get_vertices(), po.get_vertices().len());
    let pbt = fa(&pb.get_transformed_vertices(), 8);
    let pba = fs(pb.area());
    let pbr = *pb.get_bounding_rectangle();
    let ocp = Intersector::overlap_convex_polygons(&pa, &pb, Some(&mut mtv));
    out.push(format!(
        "polyclip {} {} {} {} {} {}{} {}{}{} {}{}",
        clip,
        pov,
        pbt,
        pba,
        pbr,
        pb.contains(4.0, 2.0),
        pb.contains(-1.0, 2.0),
        ocp,
        mtv.normal,
        fs(mtv.depth),
        Intersector::intersect_segment_polygon(&Vec2::new(-5.0, 2.0), &Vec2::new(1.0, 2.0), &pb),
        Intersector::intersect_line_polygon(&Vec2::new(-50.0, 2.0), &Vec2::new(-49.0, 2.0), &pb)
    ));

    // Hulls & triangulators
    let mut cloud = FloatSeq::new();
    for _ in 0..40 {
        let x = r.random_range(-50.0, 50.0);
        let y = r.random_range(-50.0, 50.0);
        cloud.add2(x, y);
    }
    let mut hull = ConvexHull::new();
    let hp = hull.compute_polygon_seq(&cloud, false);
    out.push(format!("hull {}", fa(&hp.items, hp.size as usize)));
    out.push(format!("hullIdx {}", hull.compute_indices_seq(&cloud, false, false)));
    out.push(format!("hullIdxDown {}", hull.compute_indices_seq(&cloud, false, true)));
    let mut del = DelaunayTriangulator::new();
    let tris = del.compute_triangles_seq(&cloud, false).clone();
    out.push(format!("delaunay {}", sa(&tris.items, tris.size as usize)));
    let mut trimmed = ShortSeq::from_seq(&tris);
    let hull_arr = hull.compute_polygon_seq(&cloud, false).to_array();
    let reduced = [hull_arr[0], hull_arr[1], hull_arr[2], hull_arr[3], hull_arr[6], hull_arr[7], hull_arr[10], hull_arr[11]];
    del.trim(&mut trimmed, &cloud.items, &reduced, 0, reduced.len() as i32);
    out.push(format!("trim {}", sa(&trimmed.items, trimmed.size as usize)));
    let mut ear = EarClippingTriangulator::new();
    let concave = [0.0f32, 0.0, 10.0, 0.0, 10.0, 10.0, 6.0, 4.0, 4.0, 9.0, 0.0, 10.0, -3.0, 5.0];
    let et = ear.compute_triangles_array(&concave);
    out.push(format!("ear {}", sa(&et.items, et.size as usize)));
    let concave2 = [0.0f32, 0.0, -3.0, 5.0, 0.0, 10.0, 4.0, 9.0, 6.0, 4.0, 10.0, 10.0, 10.0, 0.0];
    let et = ear.compute_triangles_array(&concave2);
    out.push(format!("ear2 {}", sa(&et.items, et.size as usize)));

    // Bresenham
    let mut br = Bresenham2::new();
    let mut bs = String::from("bres");
    for pt in br.line(0, 0, 7, -3).iter() {
        bs += &pt.to_string();
    }
    bs += " |";
    let mut nd = Seq::new();
    for pt in Bresenham2::line_no_diagonal(0, 0, -4, 3, &mut nd).iter() {
        bs += &pt.to_string();
    }
    bs += " |";
    Bresenham2::line_each(2, 2, -3, 5, |x, y| bs += &format!("{x},{y} "));
    out.push(bs);

    // Paths
    let cps = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(3.0, 5.0),
        Vec2::new(7.0, 6.0),
        Vec2::new(10.0, 1.0),
        Vec2::new(12.0, -4.0),
        Vec2::new(15.0, 0.0),
    ];
    let bez = Bezier::new(&cps[0..4]);
    let bez2 = Bezier::new(&cps[0..3]);
    let cat = CatmullRomSpline::new(cps.clone(), true);
    let cat2 = CatmullRomSpline::new(cps.clone(), false);
    let bsp = BSpline::new(cps.clone(), 3, false);
    let bsp2 = BSpline::new(cps.clone(), 3, true);
    let mut path = String::from("paths");
    for t in [0.0f32, 0.13, 0.5, 0.77, 1.0] {
        let v = |f: &dyn Fn(&mut Vec2)| {
            let mut o = Vec2::default();
            f(&mut o);
            o.to_string()
        };
        path += " ";
        path += &v(&|o| {
            bez.value_at(o, t);
        });
        path += &v(&|o| {
            bez.derivative_at(o, t);
        });
        path += &v(&|o| {
            bez2.value_at(o, t);
        });
        path += &v(&|o| {
            bez2.derivative_at(o, t);
        });
        path += &v(&|o| {
            cat.value_at(o, t);
        });
        path += &v(&|o| {
            cat.derivative_at(o, t);
        });
        path += &v(&|o| {
            cat2.value_at(o, t);
        });
        path += &v(&|o| {
            bsp.value_at(o, t);
        });
        path += &v(&|o| {
            bsp.derivative_at(o, t);
        });
        path += &v(&|o| {
            bsp2.value_at(o, t);
        });
    }
    out.push(path);
    let probe = Vec2::new(6.0, 4.0);
    out.push(format!(
        "approx {} {} {} {} {} {} {} {} {} {}",
        fs(bez.approx_length(20)),
        fs(bez.approximate(&probe)),
        fs(cat.approx_length(30)),
        fs(cat.approximate(&probe)),
        cat.nearest(&probe),
        fs(cat2.approx_length(25)),
        fs(bsp.approx_length(25)),
        fs(bsp.approximate(&probe)),
        fs(bsp2.approximate(&probe)),
        bsp.knots
    ));

    // Polyline
    let mut pl = Polyline::with_vertices(vec![0.0, 0.0, 3.0, 4.0, 6.0, 0.0, 10.0, 2.0]);
    pl.set_scale(2.0, 0.5);
    pl.set_rotation(45.0);
    pl.set_position(1.0, 1.0);
    let l1 = pl.get_length();
    let l2 = pl.get_scaled_length();
    out.push(format!("polyline {} {} {}", fs(l1), fs(l2), fa(pl.get_transformed_vertices(), 8)));

    // WindowedMean / FloatCounter / Extrapolator / LinearRegression
    let mut wm = WindowedMean::new(5);
    let mut fc = FloatCounter::new(4);
    let mut ws = String::from("mean");
    for _ in 0..9 {
        let v = r.random_range(-10.0, 10.0);
        wm.add(v);
        fc.put(v);
        ws += &format!(
            " {}/{}/{}/{}/{}/{}",
            fs(wm.mean()),
            fs(wm.raw_mean()),
            fs(wm.standard_deviation()),
            fs(fc.value),
            fs(fc.min),
            fs(fc.max)
        );
    }
    ws += &format!(" {} {} {} {} {}", fs(wm.lowest()), fs(wm.highest()), fs(wm.oldest()), fs(wm.latest()), fa(&wm.get_window_values(), 5));
    out.push(ws);
    let mut ex = Extrapolator::new(2);
    ex.reset(0.0, 0.05, &[1.0, 2.0]);
    let mut es = String::from("extrap");
    let mut o2 = [0.0f32; 2];
    let mut ov2 = [0.0f32; 2];
    for i in 1..8 {
        let pt = i as f64 * 0.1;
        let ct = pt + 0.03 + (i % 3) as f64 * 0.01;
        let ok = ex.add_sample(pt, ct, &[1.0 + i as f32 * 0.7, 2.0 - i as f32 * 0.3]);
        let rd = ex.read_position_vel(ct + 0.02, &mut o2, Some(&mut ov2));
        es += &format!(" {ok}{rd}{}{}", fa(&o2, 2), fa(&ov2, 2));
    }
    es += &format!(" {} {}", double_to_string(ex.estimate_latency()), double_to_string(ex.estimate_update_time()));
    let mut ex1 = Extrapolator::new(1);
    ex1.reset1_vel(0.0, 0.0, 5.0, 1.0);
    ex1.add_sample1(0.1, 0.12, 5.2);
    es += &format!(" {}", fs(ex1.read_position1(0.15)));
    out.push(es);
    let mut lrp = Seq::new();
    for i in 0..10 {
        let y = i as f32 * 2.5 + r.random_range(-1.0, 1.0);
        lrp.add(Vec2::new(i as f32, y));
    }
    let mut lr = LinearRegression::default();
    lr.calculate(&lrp);
    let mut sp = Spring1D::new(0.3, 2.0);
    sp.target = 10.0;
    for _ in 0..5 {
        sp.update(1.0 / 60.0);
    }
    out.push(format!(
        "lr {} {} {} spring {} {}",
        fs(lr.slope),
        fs(lr.intercept),
        fs(lr.predict(3.3)),
        fs(sp.value),
        fs(sp.velocity)
    ));

    // BoundingBox
    let mut bb = BoundingBox::new();
    bb.inf();
    bb.ext(&Vec3::new(1.0, 2.0, 3.0)).ext(&Vec3::new(-1.0, 5.0, 0.5)).ext_xyz(4.0, -2.0, 1.0);
    let mut bb2 = BoundingBox::from_min_max(&Vec3::new(3.0, 3.0, 3.0), &Vec3::new(0.0, 0.0, 0.0));
    let s_bb = bb.to_string();
    let cen3 = *bb.get_center(&mut Vec3::default());
    let dim3 = *bb.get_dimensions(&mut Vec3::default());
    let inter = bb.intersects(&bb2);
    let cont = bb.contains_box(&bb2);
    let s_bb2 = bb2.ext_sphere(&Vec3::new(5.0, -1.0, 2.0), 1.0).to_string();
    let s_bb3 = bb.ext_box(&bb2).to_string();
    out.push(format!("bbox {s_bb} {cen3} {dim3} {inter} {cont} {s_bb2} {s_bb3} {}", bb.is_valid()));

    // QuadTree
    let mut qt: QuadTree<Box_> = QuadTree::new(Rect::new(0.0, 0.0, 200.0, 200.0));
    let mut boxes: Seq<Box_> = Seq::new();
    for i in 0..60 {
        let x = r.random_range(0.0, 190.0);
        let y = r.random_range(0.0, 190.0);
        let w = r.random_range(1.0, 12.0);
        let h = r.random_range(1.0, 12.0);
        let bx = Box_ { id: i, x, y, w, h };
        boxes.add(bx.clone());
        qt.insert(bx);
    }
    let mut qs = String::from("quad");
    qt.intersect_each(40.0, 40.0, 80.0, 70.0, &mut |bx| qs += &format!(" {}", bx.id));
    qs += " |";
    for i in (0..60).step_by(3) {
        qt.remove(boxes.get(i));
    }
    qt.intersect_each(0.0, 0.0, 120.0, 120.0, &mut |bx| qs += &format!(" {}", bx.id));
    qs += &format!(" |{} {}", qt.total_objects, qt.any(150.0, 150.0, 5.0, 5.0));
    let mut qf: QuadTree<Box_> = QuadTree::new(Rect::new(0.0, 0.0, 200.0, 200.0));
    qf.fill(&boxes);
    let mut outb = Seq::new();
    qf.intersect_rect(&Rect::new(10.0, 60.0, 100.0, 100.0), &mut outb);
    qs += " |";
    for bx in outb.iter() {
        qs += &format!(" {}", bx.id);
    }
    let mut allb = Seq::new();
    qf.get_objects(&mut allb);
    qs += " |";
    for bx in allb.iter() {
        qs += &format!(" {}", bx.id);
    }
    out.push(qs);
    let boxes_rc = Rc::new(boxes.clone());
    let mut iqt = IntQuadTree::new(
        Rect::new(0.0, 0.0, 200.0, 200.0),
        Rc::new(move |id, o: &mut Rect| {
            let bx = boxes_rc.get(id);
            o.set(bx.x, bx.y, bx.w, bx.h);
        }),
    );
    for i in 0..60 {
        iqt.insert(i);
    }
    for i in (1..60).step_by(4) {
        iqt.remove(i);
    }
    let mut iout = IntSeq::new();
    iqt.intersect(30.0, 20.0, 90.0, 120.0, &mut iout);
    let mut iall = IntSeq::new();
    iqt.get_objects(&mut iall);
    out.push(format!("intquad {} | {} {}", iout, iall, iqt.total_objects));

    // CumulativeDistribution
    let mut cd = CumulativeDistribution::new();
    cd.add_interval("a", 1.0);
    cd.add_interval("b", 3.0);
    cd.add_interval("c", 0.5);
    cd.add_interval("d", 2.0);
    cd.generate_normalized();
    let mut cds = String::from("cdist");
    for pr in [0.0f32, 0.1, 0.15384616, 0.3, 0.6, 0.65, 0.9, 1.0] {
        cds += &format!(" {}", cd.value_at(pr));
    }
    out.push(cds);
    out
}

#[test]
fn geom_matches_java() {
    let golden: Vec<&str> = include_str!("../../../oracle/golden/GeomOracle.txt").lines().collect();
    let got = run();
    for (i, (g, j)) in got.iter().zip(golden.iter()).enumerate() {
        assert_eq!(g, j, "line {i} differs");
    }
    assert_eq!(got.len(), golden.len());
}

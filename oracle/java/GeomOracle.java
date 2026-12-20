import arc.struct.*;
import arc.math.*;
import arc.math.geom.*;
import arc.util.pooling.*;

public class GeomOracle{
    static void p(String s){ System.out.println(s); }

    static String fa(float[] a, int n){
        StringBuilder b = new StringBuilder("[");
        for(int i = 0; i < n; i++){ if(i > 0) b.append(','); b.append(a[i]); }
        return b.append(']').toString();
    }

    static String sa(short[] a, int n){
        StringBuilder b = new StringBuilder("[");
        for(int i = 0; i < n; i++){ if(i > 0) b.append(','); b.append(a[i]); }
        return b.append(']').toString();
    }

    static class Box implements QuadTree.QuadTreeObject{
        int id; float x, y, w, h;
        Box(int id, float x, float y, float w, float h){ this.id = id; this.x = x; this.y = y; this.w = w; this.h = h; }
        public void hitbox(Rect out){ out.set(x, y, w, h); }
    }

    public static void main(String[] args){
        Rand r = new Rand(1234);

        // Point2
        StringBuilder ps = new StringBuilder("point2");
        int[][] pts = {{0, 0}, {5, -3}, {-1, -1}, {32767, -32768}, {40000, 70000}, {-12, 900}};
        for(int[] pt : pts){
            int packed = Point2.pack(pt[0], pt[1]);
            Point2 u = Point2.unpack(packed);
            ps.append(' ').append(packed).append(u).append(Point2.x(packed)).append('/').append(Point2.y(packed)).append('#').append(u.hashCode());
        }
        Point2 rp = new Point2(3, 7);
        ps.append(" rot ").append(rp.cpy().rotate(1)).append(rp.cpy().rotate(-3)).append(rp.cpy().rotate(6)).append(' ').append(rp.dst(-2, 4)).append(' ').append(new Point3(1, -2, 3).hashCode());
        p(ps.toString());

        // Rect
        Rect a = new Rect(1.5f, -2f, 10f, 4.25f), b = new Rect(5f, 0f, 3f, 30f);
        p("rect " + a + " " + a.hashCode() + " " + new Rect(a).merge(b) + " " + new Rect(a).merge(-7f, 3.3f) + " " + a.overlaps(b) + " " + a.contains(b) + " "
            + new Rect(a).fitInside(b) + " " + new Rect(a).fitOutside(b) + " " + new Rect().fromString("[1.0,-2.5,3.75,1.0E10]") + " " + new Rect(a).grow(3f).setCenter(0f, 0f)
            + " " + a.getAspectRatio() + " " + new Rect(1, 1, -3, -4).normalize() + " " + a.contains(new Circle(5f, 0f, 1.9f)));
        Rect ir = new Rect();
        p("intersectRects " + Intersector.intersectRectangles(a, b, ir) + " " + ir);

        // Circle / Ellipse
        Circle c1 = new Circle(1f, 2f, 3.5f), c2 = new Circle(4f, 2.5f, 1f);
        Ellipse el = new Ellipse(1f, 1f, 6f, 2.5f);
        p("circle " + c1 + " " + c1.hashCode() + " " + c1.overlaps(c2) + " " + c1.contains(c2) + " " + c1.circumference() + " " + c1.area() + " "
            + el.hashCode() + " " + el.circumference() + " " + el.area() + " " + el.contains(3.5f, 1.4f) + " " + Intersector.overlaps(c1, b));

        // Geometry
        float[] poly = {0f, 0f, 10f, 0f, 12f, 7.5f, 5f, 11f, -3f, 6f};
        Vec2 cen = Geometry.polygonCentroid(poly, 0, poly.length, new Vec2());
        p("geom " + Geometry.polygonArea(poly, 0, poly.length) + " " + cen + " " + Geometry.isClockwise(poly, 0, poly.length) + " "
            + Geometry.triangleCircumcenter(0f, 0f, 4f, 1f, 1f, 5f, new Vec2()) + " " + Geometry.triangleCircumradius(0f, 0f, 4f, 1f, 1f, 5f) + " "
            + Geometry.triangleQuality(1f, 2f, 4f, 1f, 1f, 5f) + " " + Geometry.triangleArea(0f, 0f, 4f, 1f, 1f, 5f) + " "
            + Geometry.lowestPositiveRoot(1f, -3f, 2f) + " " + Geometry.lowestPositiveRoot(1f, 1f, 2f) + " " + Geometry.colinear(0, 0, 1, 1, 2, 2.0000001f) + " "
            + Geometry.quadrilateralCentroid(0, 0, 4, 0, 4, 3, 0, 5, new Vec2()) + " " + fa(Geometry.regPoly(5, 3f), 10));
        float[] cw = {0f, 0f, 0f, 5f, 5f, 5f, 5f, 0f};
        Geometry.ensureCCW(cw);
        p("ccw " + fa(cw, cw.length) + " " + Geometry.raycastRect(-5f, 1f, 10f, 2f, new Rect(0f, 0f, 4f, 4f)) + " " + Geometry.raycastRect(-5f, 10f, 10f, 12f, new Rect(0f, 0f, 4f, 4f))
            + " " + Geometry.overlap(new Rect(0, 0, 4, 4), new Rect(3, 1, 4, 4), true) + " " + Geometry.d4(-1) + Geometry.d8(9) + Geometry.d8edge(6) + Geometry.d4x(5));
        StringBuilder gs = new StringBuilder("circlept");
        Geometry.circle(10, 10, 2, (x, y) -> gs.append(' ').append(x).append(',').append(y));
        Geometry.circle(1, 1, 5, 5, 2, (x, y) -> gs.append(' ').append(x).append(';').append(y));
        p(gs.toString());
        StringBuilder rs = new StringBuilder("raycast");
        boolean hit = Geometry.raycast(0, 0, 7, -3, (x, y) -> { rs.append(' ').append(x).append(',').append(y); return x == 5; });
        p(rs + " " + hit);
        for(float idx : new float[]{1.5f, 2f, 3.5f}){
            Vec2[] pc = Geometry.pixelCircle(idx);
            StringBuilder pcs = new StringBuilder("pixelCircle " + idx);
            for(Vec2 v : pc) pcs.append(' ').append(v);
            p(pcs.toString());
        }
        Vec2 bary = Geometry.toBarycoord(new Vec2(1f, 1f), new Vec2(0, 0), new Vec2(4, 0), new Vec2(0, 4), new Vec2());
        p("bary " + bary + " " + Geometry.barycoordInsideTriangle(bary) + " " + Geometry.fromBarycoord(bary, new Vec2(0, 0), new Vec2(4, 0), new Vec2(0, 4), new Vec2()) + " " + Geometry.fromBarycoord(bary, 1f, 2f, 3f));
        StringBuilder ls = new StringBuilder("iterLine");
        float off = Geometry.iterateLine(0f, 0f, 0f, 10f, 3f, 2f, (x, y) -> ls.append(' ').append(x).append(',').append(y));
        p(ls + " " + off);

        // Intersector
        Vec2 iv = new Vec2();
        p("isect " + Intersector.intersectSegments(0f, 0f, 10f, 10f, 0f, 10f, 10f, 0f, iv) + iv + " " + Intersector.intersectSegments(0f, 0f, 1f, 1f, 5f, 0f, 6f, -2f, null)
            + " " + Intersector.intersectLines(0f, 0f, 1f, 1f, 5f, 0f, 6f, -2f, iv) + iv + " " + Intersector.isInPolygon(poly, 0, poly.length, 5f, 5f) + Intersector.isInPolygon(poly, 0, poly.length, 11.5f, 9f)
            + " " + Intersector.distanceSegmentPoint(0f, 0f, 10f, 0f, 3f, 4f) + " " + Intersector.distanceSegmentPoint(0f, 0f, 10f, 0f, -3f, 4f) + " " + Intersector.distanceLinePoint(0f, 0f, 10f, 3f, -3f, 4f)
            + " " + Intersector.intersectSegmentCircle(new Vec2(0, 0), new Vec2(10, 0), new Vec2(5, 1), 2f) + " " + Intersector.isInsideHexagon(0f, 0f, 4f, 1f, 1.5f)
            + " " + Intersector.isInRegularPolygon(6, 0f, 0f, 5f, 15f, 4.5f, 1f) + " " + Intersector.intersectSegmentRectangle(-1f, -1f, 2f, 3f, new Rect(1, 1, 5, 5))
            + " " + Intersector.intersectSegmentRectangleFast(-1f, -1f, 2f, 3f, 1, 1, 5, 5) + " " + Intersector.pointLineSide(0f, 0f, 1f, 1f, 0f, 5f)
            + " " + Intersector.isInTriangle(1f, 1f, 0f, 0f, 4f, 0f, 0f, 4f) + " " + Intersector.intersectRayRay(new Vec2(0, 0), new Vec2(1, 0), new Vec2(5, -5), new Vec2(0, 1)));
        Vec2 disp = new Vec2();
        float dd = Intersector.intersectSegmentCircleDisplace(new Vec2(0, 0), new Vec2(10, 0), new Vec2(5, 1), 2f, disp);
        Intersector.MinimumTranslationVector mtv = new Intersector.MinimumTranslationVector();
        float[] sq1 = {0f, 0f, 4f, 0f, 4f, 4f, 0f, 4f}, sq2 = {3f, 1f, 7f, 2f, 6f, 6f, 2.5f, 5f};
        boolean ov = Intersector.overlapConvexPolygons(sq1, sq2, mtv);
        p("isect2 " + dd + disp + " " + ov + mtv.normal + mtv.depth + " " + Intersector.intersectPolygons(sq1, sq2) + " " + Intersector.intersectPolygons(sq1, new float[]{10, 10, 12, 10, 11, 12}));
        Polygon pa = new Polygon(sq1), pb = new Polygon(sq2), po = new Polygon();
        pb.setRotation(30f); pb.setOrigin(4f, 3f); pb.setScale(1.5f, 0.75f); pb.translate(0.5f, -1f);
        p("polyclip " + Intersector.intersectPolygons(pa, pb, po) + " " + fa(po.getVertices(), po.getVertices().length) + " " + fa(pb.getTransformedVertices(), 8) + " " + pb.area()
            + " " + pb.getBoundingRectangle() + " " + pb.contains(4f, 2f) + pb.contains(-1f, 2f) + " " + Intersector.overlapConvexPolygons(pa, pb, mtv) + mtv.normal + mtv.depth
            + " " + Intersector.intersectSegmentPolygon(new Vec2(-5, 2), new Vec2(1, 2), pb) + Intersector.intersectLinePolygon(new Vec2(-50, 2), new Vec2(-49, 2), pb));

        // Hulls & triangulators
        FloatSeq cloud = new FloatSeq();
        for(int i = 0; i < 40; i++) cloud.add(r.random(-50f, 50f), r.random(-50f, 50f));
        ConvexHull hull = new ConvexHull();
        FloatSeq hp = hull.computePolygon(cloud, false);
        p("hull " + fa(hp.items, hp.size));
        IntSeq hi = hull.computeIndices(cloud, false, false);
        p("hullIdx " + hi);
        hi = hull.computeIndices(cloud, false, true);
        p("hullIdxDown " + hi);
        DelaunayTriangulator del = new DelaunayTriangulator();
        ShortSeq tris = del.computeTriangles(cloud, false);
        p("delaunay " + sa(tris.items, tris.size));
        ShortSeq trimmed = new ShortSeq(tris);
        float[] hullArr = hull.computePolygon(cloud, false).toArray();
        float[] reduced = {hullArr[0], hullArr[1], hullArr[2], hullArr[3], hullArr[6], hullArr[7], hullArr[10], hullArr[11]};
        del.trim(trimmed, cloud.items, reduced, 0, reduced.length);
        p("trim " + sa(trimmed.items, trimmed.size));
        EarClippingTriangulator ear = new EarClippingTriangulator();
        float[] concave = {0, 0, 10, 0, 10, 10, 6, 4, 4, 9, 0, 10, -3, 5};
        ShortSeq et = ear.computeTriangles(concave);
        p("ear " + sa(et.items, et.size));
        float[] concave2 = {0, 0, -3, 5, 0, 10, 4, 9, 6, 4, 10, 10, 10, 0};
        et = ear.computeTriangles(concave2);
        p("ear2 " + sa(et.items, et.size));

        // Bresenham
        Bresenham2 br = new Bresenham2();
        StringBuilder bs = new StringBuilder("bres");
        for(Point2 pt : br.line(0, 0, 7, -3)) bs.append(pt);
        bs.append(" |");
        for(Point2 pt : br.lineNoDiagonal(0, 0, -4, 3, Pools.get(Point2.class, Point2::new), new Seq<>())) bs.append(pt);
        bs.append(" |");
        Bresenham2.line(2, 2, -3, 5, (x, y) -> bs.append(x).append(',').append(y).append(' '));
        p(bs.toString());

        // Paths
        Vec2[] cps = {new Vec2(0, 0), new Vec2(3, 5), new Vec2(7, 6), new Vec2(10, 1), new Vec2(12, -4), new Vec2(15, 0)};
        Bezier<Vec2> bez = new Bezier<>(cps[0], cps[1], cps[2], cps[3]);
        Bezier<Vec2> bez2 = new Bezier<>(cps[0], cps[1], cps[2]);
        CatmullRomSpline<Vec2> cat = new CatmullRomSpline<>(cps, true);
        CatmullRomSpline<Vec2> cat2 = new CatmullRomSpline<>(cps, false);
        BSpline<Vec2> bsp = new BSpline<>(cps, 3, false);
        BSpline<Vec2> bsp2 = new BSpline<>(cps, 3, true);
        StringBuilder path = new StringBuilder("paths");
        for(float t : new float[]{0f, 0.13f, 0.5f, 0.77f, 1f}){
            path.append(' ').append(bez.valueAt(new Vec2(), t)).append(bez.derivativeAt(new Vec2(), t)).append(bez2.valueAt(new Vec2(), t)).append(bez2.derivativeAt(new Vec2(), t))
                .append(cat.valueAt(new Vec2(), t)).append(cat.derivativeAt(new Vec2(), t)).append(cat2.valueAt(new Vec2(), t))
                .append(bsp.valueAt(new Vec2(), t)).append(bsp.derivativeAt(new Vec2(), t)).append(bsp2.valueAt(new Vec2(), t));
        }
        p(path.toString());
        Vec2 probe = new Vec2(6f, 4f);
        p("approx " + bez.approxLength(20) + " " + bez.approximate(probe) + " " + cat.approxLength(30) + " " + cat.approximate(probe) + " " + cat.nearest(probe)
            + " " + cat2.approxLength(25) + " " + bsp.approxLength(25) + " " + bsp.approximate(probe) + " " + bsp2.approximate(probe) + " " + bsp.knots);

        // Polyline
        Polyline pl = new Polyline(new float[]{0, 0, 3, 4, 6, 0, 10, 2});
        pl.setScale(2f, 0.5f); pl.setRotation(45f); pl.setPosition(1f, 1f);
        p("polyline " + pl.getLength() + " " + pl.getScaledLength() + " " + fa(pl.getTransformedVertices(), 8));

        // WindowedMean / FloatCounter / Extrapolator / LinearRegression
        WindowedMean wm = new WindowedMean(5);
        FloatCounter fc = new FloatCounter(4);
        StringBuilder ws = new StringBuilder("mean");
        for(int i = 0; i < 9; i++){
            float v = r.random(-10f, 10f);
            wm.add(v);
            fc.put(v);
            ws.append(' ').append(wm.mean()).append('/').append(wm.rawMean()).append('/').append(wm.standardDeviation()).append('/').append(fc.value).append('/').append(fc.min).append('/').append(fc.max);
        }
        ws.append(' ').append(wm.lowest()).append(' ').append(wm.highest()).append(' ').append(wm.oldest()).append(' ').append(wm.latest()).append(' ').append(fa(wm.getWindowValues(), 5));
        p(ws.toString());
        Extrapolator ex = new Extrapolator(2);
        ex.reset(0.0, 0.05, new float[]{1f, 2f});
        StringBuilder es = new StringBuilder("extrap");
        float[] out = new float[2], outv = new float[2];
        for(int i = 1; i < 8; i++){
            double pt = i * 0.1, ct = pt + 0.03 + (i % 3) * 0.01;
            boolean ok = ex.addSample(pt, ct, new float[]{1f + i * 0.7f, 2f - i * 0.3f});
            boolean rd = ex.readPosition(ct + 0.02, out, outv);
            es.append(' ').append(ok).append(rd).append(fa(out, 2)).append(fa(outv, 2));
        }
        es.append(' ').append(ex.estimateLatency()).append(' ').append(ex.estimateUpdateTime());
        Extrapolator ex1 = new Extrapolator(1);
        ex1.reset(0.0, 0.0, 5f, 1f);
        ex1.addSample(0.1, 0.12, 5.2f);
        es.append(' ').append(ex1.readPosition(0.15));
        p(es.toString());
        Seq<Vec2> lrp = new Seq<>();
        for(int i = 0; i < 10; i++) lrp.add(new Vec2(i, i * 2.5f + r.random(-1f, 1f)));
        LinearRegression lr = new LinearRegression();
        lr.calculate(lrp);
        Spring1D sp = new Spring1D(0.3f, 2f);
        sp.target = 10f;
        for(int i = 0; i < 5; i++) sp.update(1f / 60f);
        p("lr " + lr.slope + " " + lr.intercept + " " + lr.predict(3.3f) + " spring " + sp.value + " " + sp.velocity);

        // BoundingBox
        BoundingBox bb = new BoundingBox();
        bb.inf();
        bb.ext(new Vec3(1, 2, 3)).ext(new Vec3(-1, 5, 0.5f)).ext(4, -2, 1);
        BoundingBox bb2 = new BoundingBox(new Vec3(3, 3, 3), new Vec3(0, 0, 0));
        p("bbox " + bb + " " + bb.getCenter(new Vec3()) + " " + bb.getDimensions(new Vec3()) + " " + bb.intersects(bb2) + " " + bb.contains(bb2) + " " + bb2.ext(new Vec3(5, -1, 2), 1f) + " " + bb.ext(bb2) + " " + bb.isValid());

        // QuadTree
        QuadTree<Box> qt = new QuadTree<>(new Rect(0, 0, 200, 200));
        Seq<Box> boxes = new Seq<>();
        for(int i = 0; i < 60; i++){
            Box bx = new Box(i, r.random(0f, 190f), r.random(0f, 190f), r.random(1f, 12f), r.random(1f, 12f));
            boxes.add(bx);
            qt.insert(bx);
        }
        StringBuilder qs = new StringBuilder("quad");
        qt.intersect(40f, 40f, 80f, 70f, (Box bx) -> qs.append(' ').append(bx.id));
        qs.append(" |");
        for(int i = 0; i < 60; i += 3) qt.remove(boxes.get(i));
        qt.intersect(0f, 0f, 120f, 120f, (Box bx) -> qs.append(' ').append(bx.id));
        qs.append(" |").append(qt.totalObjects).append(' ').append(qt.any(150f, 150f, 5f, 5f));
        QuadTree<Box> qf = new QuadTree<>(new Rect(0, 0, 200, 200));
        qf.fill(boxes);
        Seq<Box> outb = new Seq<>();
        qf.intersect(new Rect(10f, 60f, 100f, 100f), outb);
        qs.append(" |");
        for(Box bx : outb) qs.append(' ').append(bx.id);
        Seq<Box> allb = new Seq<>();
        qf.getObjects(allb);
        qs.append(" |");
        for(Box bx : allb) qs.append(' ').append(bx.id);
        p(qs.toString());
        IntQuadTree iqt = new IntQuadTree(new Rect(0, 0, 200, 200), (id, o) -> { Box bx = boxes.get(id); o.set(bx.x, bx.y, bx.w, bx.h); });
        for(int i = 0; i < 60; i++) iqt.insert(i);
        for(int i = 1; i < 60; i += 4) iqt.remove(i);
        IntSeq iout = new IntSeq();
        iqt.intersect(30f, 20f, 90f, 120f, iout);
        IntSeq iall = new IntSeq();
        iqt.getObjects(iall);
        p("intquad " + iout + " | " + iall + " " + iqt.totalObjects);

        // CumulativeDistribution
        CumulativeDistribution<String> cd = new CumulativeDistribution<>();
        cd.add("a", 1f); cd.add("b", 3f); cd.add("c", 0.5f); cd.add("d", 2f);
        cd.generateNormalized();
        StringBuilder cds = new StringBuilder("cdist");
        for(float pr : new float[]{0f, 0.1f, 0.15384616f, 0.3f, 0.6f, 0.65f, 0.9f, 1f}) cds.append(' ').append(cd.value(pr));
        p(cds.toString());
    }
}

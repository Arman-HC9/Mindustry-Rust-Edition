import arc.graphics.g3d.*;
import arc.math.geom.*;
import arc.struct.*;

/** arc g3d: Mat3D, Quat, Camera3D, Frustum, Icosphere, Plane, Intersector3D (float bits printed with Float.toString). */
public class G3DOracle{
    static StringBuilder out = new StringBuilder();

    static void p(String label, Object... values){
        out.append(label);
        for(Object v : values) out.append(' ').append(v);
        out.append('\n');
    }

    static String m(Mat3D m){
        StringBuilder b = new StringBuilder();
        for(float f : m.val) b.append(f).append(',');
        return b.toString();
    }

    static String q(Quat q){
        return q.x + "," + q.y + "," + q.z + "," + q.w;
    }

    static String v(Vec3 v){
        return v.x + "," + v.y + "," + v.z;
    }

    public static void main(String[] args){
        Quat a = new Quat().setEulerAngles(30, 45, 60);
        p("euler", q(a), a.getYaw(), a.getPitch(), a.getRoll(), a.getGimbalPole());
        Quat b = new Quat(new Vec3(1, 2, 3), 77);
        p("axis", q(b), b.len(), b.getAngle());
        Quat s = new Quat(a).slerp(b, 0.3f);
        p("slerp", q(s));
        p("slerpNear", q(new Quat(a).slerp(new Quat(a).mul(new Quat(new Vec3(0, 1, 0), 2)), 0.5f)));
        p("exp", q(new Quat(b).exp(0.37f)), q(new Quat(0.0001f, 0, 0, 1).exp(2)));
        Vec3 axis = new Vec3();
        float ang = new Quat(b).getAxisAngle(axis);
        p("axisAngle", ang, v(axis));
        Quat swing = new Quat(), twist = new Quat();
        a.getSwingTwist(0, 1, 0, swing, twist);
        p("swingTwist", q(swing), q(twist), a.getAngleAround(0, 1, 0), a.getAngleAround(new Vec3(1, 0, 0)));
        p("cross", q(new Quat().setFromCross(new Vec3(1, 0, 0), new Vec3(0, 0.6f, 0.8f))));
        p("transform", v(a.transform(new Vec3(1, 2, 3))));
        p("mulLeft", q(new Quat(a).mulLeft(b)), q(new Quat(a).mul(b).nor()));
        p("slerpAll", q(new Quat().slerp(new Quat[]{a, b, s})), q(new Quat().slerp(new Quat[]{a, b}, new float[]{0.25f, 0.75f})));
        p("hash", a.hashCode(), a.equals(new Quat(a)), a.dot(b), a.isIdentity(), new Quat().isIdentity(0.1f));

        Mat3D mat = new Mat3D(new Vec3(1, 2, 3), a, new Vec3(2, 0.5f, 1.5f));
        p("trs", m(mat));
        p("det", mat.det(), mat.det3x3());
        Mat3D inv = new Mat3D(mat).inv();
        p("inv", m(inv));
        p("mul", m(new Mat3D(mat).mul(inv)), m(new Mat3D(mat).mulLeft(inv)));
        p("tra", m(new Mat3D(mat).tra()));
        p("scale", v(mat.getScale(new Vec3())), mat.getScaleX(), mat.getScaleY(), mat.getScaleZ());
        p("rotation", q(mat.getRotation(new Quat(), true)), q(new Mat3D(a).getRotation(new Quat())));
        p("proj", m(new Mat3D().setToProjection(0.1f, 100f, 67f, 1.6f)), m(new Mat3D().setToProjection(-1, 2, -3, 4, 0.5f, 50)));
        p("ortho", m(new Mat3D().setToOrtho2D(10, 20, 300, 200)), m(new Mat3D().setToOrtho(-5, 5, -3, 3, -1, 10)));
        p("lookAt", m(new Mat3D().setToLookAt(new Vec3(1, 2, 3), new Vec3(-1, 0.5f, 2), new Vec3(0, 1, 0))));
        p("world", m(new Mat3D().setToWorld(new Vec3(1, 2, 3), new Vec3(0, 0, -1), new Vec3(0, 1, 0))));
        p("rot", m(new Mat3D().setToRotation(new Vec3(1, 1, 0), 33)), m(new Mat3D().setToRotation(new Vec3(1, 0, 0), new Vec3(0, 1, 0))));
        p("euler3", m(new Mat3D().setFromEulerAngles(10, 20, 30)));
        Mat3D chain = new Mat3D().translate(1, 2, 3).rotate(0, 1, 0, 45).rotateRad(new Vec3(1, 0, 0), 0.3f).scale(2, 3, 4).trn(0.5f, 0, 0);
        p("chain", m(chain));
        p("normal", m(new Mat3D(chain).toNormalMatrix()));
        p("avg", m(new Mat3D(mat).avg(chain, 0.3f)), m(new Mat3D().avg(new Mat3D[]{mat, chain, inv})), m(new Mat3D().avg(new Mat3D[]{mat, chain}, new float[]{0.4f, 0.6f})));
        p("lerp", m(new Mat3D(mat).lerp(chain, 0.25f)), mat.hasRotationOrScaling(), new Mat3D().hasRotationOrScaling());
        p("prjVec", v(Mat3D.prj(new Vec3(1, 2, 3), new Mat3D().setToProjection(0.1f, 100f, 67f, 1.6f))), v(Mat3D.rot(new Vec3(1, 2, 3), mat)),
            v(Mat3D.unrotate(new Vec3(1, 2, 3), mat)), v(Mat3D.untransform(new Vec3(1, 2, 3), mat)));
        float[] vecs = {1, 2, 3, 9, 4, 5, 6, 9};
        Mat3D.prj(mat.val, vecs, 0, 2, 4);
        float[] one = {1, 2, 3};
        Mat3D.mulVec(mat.val, one);
        p("arrays", vecs[0], vecs[1], vecs[2], vecs[4], vecs[5], vecs[6], one[0], one[1], one[2]);
        p("toString", mat.toString().replace('\n', '/'));

        Camera3D cam = new Camera3D();
        cam.resize(800, 600);
        cam.position.set(3, 4, 10);
        cam.lookAt(0, 0, 0);
        cam.update();
        p("cam", v(cam.direction), v(cam.up), m(cam.combined));
        p("project", v(cam.project(new Vec3(1, 1, 1), 0, 0, 800, 600)), v(cam.unproject(new Vec3(400, 300, 0.5f), 0, 0, 800, 600)));
        Ray pick = cam.getPickRay(100, 200, 0, 0, 800, 600);
        p("pick", pick.toString());
        p("frustum", cam.frustum.containsPoint(0, 0, 0), cam.frustum.containsPoint(100, 0, 0), cam.frustum.containsSphere(new Vec3(5, 0, 0), 1),
            cam.frustum.containsBounds(0, 0, 0, 1, 1, 1), cam.frustum.containsBounds(new BoundingBox(new Vec3(50, 50, 50), new Vec3(60, 60, 60))),
            cam.frustum.containsSphereWithoutNearFar(0, 0, -200, 1));
        for(Plane pl : cam.frustum.planes) p("plane", pl.toString());
        cam.perspective = false;
        cam.update();
        p("ortho", m(cam.combined));

        MeshResult mesh = Icosphere.create(2);
        double sum = 0;
        for(int i = 0; i < mesh.vertices.size; i++) sum += mesh.vertices.get(i) * (i % 7 + 1);
        long isum = 0;
        for(int i = 0; i < mesh.indices.size; i++) isum += (long)mesh.indices.get(i) * (i % 5 + 1);
        p("ico", mesh.vertices.size, mesh.indices.size, sum, isum, mesh.vertices.get(100), mesh.vertices.get(mesh.vertices.size - 1));

        Ray ray = new Ray(new Vec3(0, 5, 0), new Vec3(0.1f, -1, 0.05f));
        Plane ground = new Plane(new Vec3(0, 1, 0), 0);
        Vec3 hit = new Vec3();
        p("rayPlane", Intersector3D.intersectRayPlane(ray, ground, hit), v(hit));
        p("linePlane", Intersector3D.intersectLinePlane(0, 5, 0, 1, -5, 2, ground, hit), v(hit));
        p("rayTri", Intersector3D.intersectRayTriangle(ray, new Vec3(-1, 0, -1), new Vec3(2, 0, -1), new Vec3(0, 0, 2), hit), v(hit));
        p("raySphere", Intersector3D.intersectRaySphere(ray, new Vec3(0.3f, 2, 0), 1.5f, hit), v(hit));
        BoundingBox box = new BoundingBox(new Vec3(-1, 0, -1), new Vec3(1, 1, 1));
        p("rayBounds", Intersector3D.intersectRayBounds(ray, box, hit), v(hit), Intersector3D.intersectRayBoundsFast(ray, box),
            Intersector3D.intersectRayBoundsFast(new Ray(new Vec3(5, 5, 5), new Vec3(1, 0, 0)), box));
        p("segPlane", Intersector3D.intersectSegmentPlane(new Vec3(0, 2, 0), new Vec3(1, -2, 1), ground, hit), v(hit));
        float[] tris = {-1, 0, -1, 2, 0, -1, 0, 0, 2, -1, 1, -1, 2, 1, -1, 0, 1, 2, -5, 0, -5, 5, 0, -5, 0, 0, 5};
        p("rayTris", Intersector3D.intersectRayTriangles(ray, tris, hit), v(hit));
        p("rayTrisIdx", Intersector3D.intersectRayTriangles(ray, tris, new short[]{0, 1, 2, 3, 4, 5}, 3, hit), v(hit));
        Seq<Vec3> vtris = Seq.with(new Vec3(-1, 0, -1), new Vec3(2, 0, -1), new Vec3(0, 0, 2));
        p("rayTrisSeq", Intersector3D.intersectRayTriangles(ray, vtris, hit), v(hit));
        Intersector3D.SplitTriangle split = new Intersector3D.SplitTriangle(5);
        Intersector3D.splitTriangle(new float[]{-1, -1, 0, 0, 0, 2, 1, 0, 1, 1, 0, 3, 0, 1, 0}, ground, split);
        p("split", split.toString());
        Intersector3D.splitTriangle(new float[]{-1, 1, 0, 0, 0, 2, -1, 0, 1, 1, 0, 3, 0, 1, 0}, ground, split);
        p("split2", split.toString());
        p("planeTest", ground.testPoint(new Vec3(0, -1, 0)), ground.distance(new Vec3(3, 4, 5)), v(ground.project(new Vec3(3, 4, 5))),
            new Plane(new Vec3(1, 2, 3), new Vec3(3, 1, 0), new Vec3(0, 0, 1)).toString());
        Sphere sp = new Sphere(new Vec3(1, 2, 3), 4);
        p("sphere", sp.volume(), sp.surfaceArea(), sp.hashCode(), sp.overlaps(new Sphere(new Vec3(8, 2, 3), 3.1f)));
        Segment seg = new Segment(new Vec3(1, 2, 3), new Vec3(4, 6, 3));
        p("segment", seg.len(), seg.len2(), seg.hashCode(), ray.hashCode(), new Ray(new Vec3(), new Vec3(1, 1, 1)).toString());

        System.out.print(out);
    }
}

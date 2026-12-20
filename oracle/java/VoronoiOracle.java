import arc.math.geom.*;
import arc.struct.*;
import mindustry.graphics.*;

import java.util.Random;

/** Voronoi.generate on pseudo-random sites (with duplicates and collinear runs). */
public class VoronoiOracle{
    static String f(float v){ return Float.toString(v); }

    static void run(String name, Vec2[] pts, float w, float h){
        Seq<Voronoi.GraphEdge> edges = Voronoi.generate(pts, 0, w, 0, h);
        System.out.println(name + ": n=" + pts.length + " edges=" + edges.size);
        for(var e : edges){
            System.out.println("  " + e.site1 + "-" + e.site2 + " " + f(e.x1) + "," + f(e.y1) + " " + f(e.x2) + "," + f(e.y2));
        }
    }

    public static void main(String[] args){
        for(int seed = 1; seed <= 6; seed++){
            Random r = new Random(seed);
            int n = 5 + seed * 9;
            Vec2[] pts = new Vec2[n];
            for(int i = 0; i < n; i++){
                pts[i] = new Vec2(r.nextFloat() * 400f, r.nextFloat() * 300f);
            }
            run("rand" + seed, pts, 400f, 300f);
        }
        // grid with collinear points and duplicates
        Vec2[] grid = new Vec2[30];
        for(int i = 0; i < 30; i++) grid[i] = new Vec2((i % 6) * 50f + 10f, (i / 6) * 40f + 5f);
        run("grid", grid, 320f, 220f);
        Vec2[] dup = {new Vec2(10, 10), new Vec2(10, 10), new Vec2(100, 80), new Vec2(60, 200), new Vec2(250, 40), new Vec2(250.5f, 40.5f), new Vec2(200, 150)};
        run("dup", dup, 300f, 300f);
    }
}

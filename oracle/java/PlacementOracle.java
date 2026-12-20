import arc.math.*;
import arc.math.geom.*;
import arc.struct.*;
import mindustry.input.Placement;
import mindustry.input.Placement.*;

/** The pure geometry of Placement: lines, rectangles and normalized areas on seeded random inputs. */
public class PlacementOracle{
    static String pts(Seq<Point2> s){
        StringBuilder b = new StringBuilder();
        for(Point2 p : s) b.append(' ').append(p.x).append(',').append(p.y);
        return b.toString();
    }

    public static void main(String[] args){
        Rand r = new Rand(42);
        for(int i = 0; i < 40; i++){
            int sx = r.random(-20, 20), sy = r.random(-20, 20), ex = r.random(-20, 20), ey = r.random(-20, 20);
            System.out.println("line " + sx + " " + sy + " " + ex + " " + ey + ":" + pts(Placement.normalizeLine(sx, sy, ex, ey)));
            System.out.println("path " + sx + " " + sy + " " + ex + " " + ey + ":" + pts(Placement.pathfindLine(false, sx, sy, ex, ey)));
            int bs = r.random(1, 4);
            System.out.println("rect " + bs + ":" + pts(Placement.normalizeRectangle(sx, sy, ex, ey, bs)));
            boolean snap = r.chance(0.5);
            int max = r.random(0, 12), rot = r.random(0, 3);
            NormalizeResult n = Placement.normalizeArea(sx, sy, ex, ey, rot, snap, max);
            System.out.println("area " + snap + " " + max + " " + rot + ": " + n.x + " " + n.y + " " + n.x2 + " " + n.y2 + " " + n.rotation);
        }
    }
}

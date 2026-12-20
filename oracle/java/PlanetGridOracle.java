import mindustry.graphics.g3d.*;
import mindustry.graphics.g3d.PlanetGrid.*;

/** PlanetGrid: icosphere subdivision grids (tiles, corners, edges with ids and coordinates). */
public class PlanetGridOracle{
    static String ids(Object[] a){
        StringBuilder s = new StringBuilder();
        for(Object o : a){
            s.append(' ');
            if(o instanceof Ptile) s.append(((Ptile)o).id);
            else if(o instanceof Corner) s.append(((Corner)o).id);
            else if(o instanceof Edge) s.append(((Edge)o).id);
            else s.append("null");
        }
        return s.toString();
    }

    public static void main(String[] args){
        for(int size = 0; size <= 3; size++){
            PlanetGrid g = PlanetGrid.create(size);
            System.out.println("grid " + size + " " + g.tiles.length + " " + g.corners.length + " " + g.edges.length + " same=" + (PlanetGrid.create(size) == g));
            for(Ptile t : g.tiles) System.out.println("t " + t.id + " " + t.edgeCount + " " + t.v + " |" + ids(t.tiles) + " |" + ids(t.corners) + " |" + ids(t.edges));
            for(Corner c : g.corners) System.out.println("c " + c.id + " " + c.v + " |" + ids(c.tiles) + " |" + ids(c.corners) + " |" + ids(c.edges));
            for(Edge e : g.edges) System.out.println("e " + e.id + " |" + ids(e.tiles) + " |" + ids(e.corners));
        }
        System.out.println(PlanetGrid.create(1).tiles[3]);
    }
}

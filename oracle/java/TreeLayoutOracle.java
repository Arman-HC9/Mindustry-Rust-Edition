import arc.math.*;
import arc.math.geom.*;
import mindustry.ui.layout.*;
import mindustry.ui.layout.BranchTreeLayout.*;
import mindustry.ui.layout.TreeLayout.*;

import java.util.*;

/** The three tree layouts of the tech tree dialogs on seeded random trees. */
public class TreeLayoutOracle{
    static class N extends TreeNode<N>{
        int id;
    }

    static String f(float v){ return Float.toString(v); }

    static N build(Rand rand, int depth, int[] counter, N parent){
        N n = new N();
        n.id = counter[0]++;
        n.parent = parent;
        n.width = 20f + rand.random(0, 4) * 8f;
        n.height = 30f;
        int kids = depth >= 4 ? 0 : (depth == 0 ? 3 : rand.random(0, 3));
        n.children = (N[])java.lang.reflect.Array.newInstance(N.class, kids);
        for(int i = 0; i < kids; i++){
            n.children[i] = build(rand, depth + 1, counter, n);
        }
        return n;
    }

    static void dump(String name, N root){
        StringBuilder s = new StringBuilder(name + ":");
        Deque<N> q = new ArrayDeque<>();
        q.add(root);
        while(!q.isEmpty()){
            N n = q.poll();
            s.append(' ').append(n.id).append('(').append(f(n.x)).append(',').append(f(n.y)).append(')');
            for(N c : n.children) q.add(c);
        }
        System.out.println(s);
    }

    public static void main(String[] args){
        for(int seed = 1; seed <= 3; seed++){
            for(TreeLocation loc : TreeLocation.values()){
                for(TreeAlignment al : TreeAlignment.values()){
                    N root = build(new Rand(seed), 0, new int[1], null);
                    BranchTreeLayout layout = new BranchTreeLayout();
                    layout.rootLocation = loc;
                    layout.alignment = al;
                    layout.gapBetweenLevels = 12f;
                    layout.gapBetweenNodes = 7f;
                    layout.layout(root);
                    Rect b = layout.getBounds();
                    dump("branch s" + seed + " " + loc + " " + al + " b=" + f(b.x) + "," + f(b.y) + "," + f(b.width) + "," + f(b.height), root);
                }
            }
            N root = build(new Rand(seed), 0, new int[1], null);
            new RowTreeLayout().layout(root);
            dump("row s" + seed, root);
            root = build(new Rand(seed), 0, new int[1], null);
            new RadialTreeLayout().layout(root);
            dump("radial s" + seed, root);
        }
    }
}

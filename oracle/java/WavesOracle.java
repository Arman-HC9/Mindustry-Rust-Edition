import arc.math.*;
import arc.struct.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.ai.*;
import mindustry.type.*;

/** Waves: default spawn list and generate(...) for several seeds, difficulties and flags. */
public class WavesOracle{
    static String f(float v){ return Float.toString(v); }

    static String desc(SpawnGroup g){
        return g.type.name + " b=" + g.begin + " e=" + g.end + " sp=" + g.spacing + " max=" + g.max + " sc=" + f(g.unitScaling) + " sh=" + f(g.shields)
            + " ss=" + f(g.shieldScaling) + " amt=" + g.unitAmount + " eff=" + (g.effect == null ? "null" : g.effect.name)
            + " items=" + (g.items == null ? "null" : g.items.item.name + "x" + g.items.amount);
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();

        Waves w = new Waves();
        Seq<SpawnGroup> d = w.get();
        System.out.println("default " + d.size);
        for(SpawnGroup g : d) System.out.println("  " + desc(g));
        System.out.println("same " + (w.get() == d));

        float[] diffs = {0f, 0.2f, 0.45f, 0.7f, 0.95f, 1f};
        long[] seeds = {1, 42, 12345};
        for(float df : diffs){
            for(long seed : seeds){
                for(int mode = 0; mode < 5; mode++){
                    Rand r = new Rand(seed);
                    Seq<SpawnGroup> s = Waves.generate(df, r, (mode & 1) != 0, mode == 2, mode == 3 || mode == 4);
                    System.out.println("gen d=" + f(df) + " seed=" + seed + " mode=" + mode + " n=" + s.size);
                    for(SpawnGroup g : s) System.out.println("  " + desc(g));
                }
            }
        }
    }
}

import arc.*;
import arc.struct.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.ai.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.io.*;
import mindustry.maps.filters.*;

import static mindustry.Vars.*;

/** The JSON form of map generation filters (Maps.readFilters / JsonIO.write(filters)). */
public class FilterJsonOracle{
    public static void main(String[] args){
        headless = true;
        Core.files = new arc.mock.MockFiles();
        Core.settings = new arc.Settings();
        Core.app = new arc.mock.MockApplication();
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.maps = new mindustry.maps.Maps();

        Seq<GenerateFilter> defaults = maps.readFilters("");
        Seq<GenerateFilter> all = new Seq<>();
        for(var p : mindustry.maps.Maps.allFilterTypes) all.add(p.get());
        System.out.println("all json " + JsonIO.write(all));

        NoiseFilter n = new NoiseFilter();
        n.seed = 7; n.scl = 12.5f; n.threshold = 0.25f; n.octaves = 4f; n.floor = Blocks.ice; n.block = Blocks.air; n.target = Blocks.stone;
        MirrorFilter m = new MirrorFilter();
        m.angle = 90; m.rotate = true; m.axisX = 0.25f; m.axisY = 1f;
        ScatterFilter s = new ScatterFilter();
        s.chance = 0.1f; s.flooronto = Blocks.sand; s.block = Blocks.sandBoulder;
        OreFilter o = new OreFilter();
        o.ore = Blocks.oreCoal; o.threshold = 0.9f; o.scl = 30f;
        Seq<GenerateFilter> some = Seq.with(n, m, s, o, new EnemySpawnFilter(), new CoreSpawnFilter(){{ amount = 3; }});
        String t2 = JsonIO.write(some);
        System.out.println("some json " + t2);
        Seq<GenerateFilter> r2 = maps.readFilters(t2);
        System.out.println("some back " + r2.size + " " + JsonIO.write(r2).equals(t2));
        for(var f : r2) System.out.println("  " + f.getClass().getSimpleName() + " seed=" + f.seed);

        String hand = "[{class:scatter,chance:0.015,flooronto:stone,block:boulder},{class:scatter,flooronto:nosuchblock},{class:enemySpawn},{class:coreSpawn,unknownfield:3,amount:2},{class:noise,scl:1e2,seed:5}]";
        Seq<GenerateFilter> r3 = maps.readFilters(hand);
        System.out.println("hand " + r3.size + " " + JsonIO.write(r3));

        for(String bad : new String[]{"{}", "[]", "[{class:nosuchfilter}]", "garbage{"}){
            Seq<GenerateFilter> r = maps.readFilters(bad);
            System.out.println("bad " + bad + " -> " + (r.size == defaults.size ? "default" : String.valueOf(r.size)));
        }
    }
}

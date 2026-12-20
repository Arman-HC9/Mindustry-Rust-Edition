import arc.struct.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.io.*;
import mindustry.type.*;

/** SpawnGroup: getSpawned/getShield over waves, JSON write and read (legacy effect ids, defaults, payloads, items, team), equals. */
public class SpawnGroupOracle{
    static String f(float v){ return Float.toString(v); }

    static String desc(SpawnGroup g){
        return g.type.name + " b=" + g.begin + " e=" + g.end + " sp=" + g.spacing + " max=" + g.max + " sc=" + f(g.unitScaling) + " sh=" + f(g.shields)
            + " ss=" + f(g.shieldScaling) + " amt=" + g.unitAmount + " spawn=" + g.spawn + " eff=" + (g.effect == null ? "null" : g.effect.name)
            + " items=" + (g.items == null ? "null" : g.items.item.name + "x" + g.items.amount) + " team=" + (g.team == null ? "null" : g.team.id)
            + " payloads=" + (g.payloads == null ? "null" : g.payloads.toString(","));
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        for(var s : Vars.content.statusEffects()) s.init();

        SpawnGroup a = new SpawnGroup(UnitTypes.dagger);
        a.begin = 2; a.end = 20; a.spacing = 3; a.max = 6; a.unitScaling = 1.5f; a.unitAmount = 2; a.shields = 10f; a.shieldScaling = 2.5f;
        SpawnGroup b = new SpawnGroup(UnitTypes.flare);
        b.unitScaling = 2f; b.max = 4; b.unitAmount = 9;
        SpawnGroup c = new SpawnGroup(UnitTypes.mace);
        c.spacing = 0; c.begin = 1; c.unitAmount = 3;
        SpawnGroup d = new SpawnGroup(UnitTypes.fortress);
        d.effect = StatusEffects.boss; d.items = new ItemStack(Items.copper, 4); d.team = Team.malis; d.spawn = 77;
        d.payloads = Seq.with(UnitTypes.flare, UnitTypes.dagger);
        StringBuilder s = new StringBuilder("spawned:");
        for(SpawnGroup g : new SpawnGroup[]{a, b, c, d}){
            s.append(" |");
            for(int w = 0; w < 30; w++) s.append(' ').append(g.getSpawned(w));
        }
        System.out.println(s);
        s = new StringBuilder("shield:");
        for(int w : new int[]{0, 1, 2, 5, 10, 25}) s.append(' ').append(f(a.getShield(w)));
        System.out.println(s + " spacing-c=" + c.spacing);
        for(SpawnGroup g : new SpawnGroup[]{a, b, c, d}){
            String json = JsonIO.write(g);
            System.out.println("json " + json);
            SpawnGroup back = JsonIO.read(SpawnGroup.class, json);
            System.out.println("back " + desc(back) + " equals=" + back.equals(g));
        }
        String[] legacy = {
            "{type:dagger,effect:8}", "{type:dagger,effect:3}", "{type:nova,effect:overdrive,amount:2,begin:5}", "{type:nope}", "{}",
            "{type:crawler,effect:\"nonexistent\",items:{item:silicon,amount:7},team:2,payloads:[flare,nope,mace]}",
            "{type:poly,scaling:3,shields:1.5,shieldScaling:0.5,max:9,spawn:5,end:12}"
        };
        for(String j : legacy){
            SpawnGroup g = JsonIO.read(SpawnGroup.class, j);
            System.out.println("read " + j + " -> " + desc(g));
        }
        System.out.println("equals " + a.equals(a.copy()) + " " + a.equals(b) + " " + canSpawn(a, 5) + " " + canSpawn(d, 77) + " " + canSpawn(d, 1));
    }

    static boolean canSpawn(SpawnGroup g, int p){ return g.canSpawn(p); }
}

import arc.struct.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.io.*;
import mindustry.type.*;
import mindustry.world.meta.*;

/** Rules through JsonIO (the JSON of the rules in saves and network): defaults, then modified, then read back. */
public class RulesOracle{
    public static void main(String[] args){
        Vars.content = new ContentLoader();
        Items.load();

        System.out.println(JsonIO.write(new Rules()));

        Rules r = new Rules();
        r.waveTeam = Team.blue;
        r.defaultTeam = Team.get(77);
        r.teams.get(Team.green).cheat = true;
        r.teams.get(Team.derelict).unitHealthMultiplier = 2.5f;
        r.tags.put("name", "test \"map\"");
        r.tags.put("b", "c");
        r.objectiveFlags.add("flagA");
        r.objectiveFlags.add("flagB");
        r.attributes.set(Attribute.heat, 2f);
        r.attributes.set(Attribute.water, -0.5f);
        r.loadout = ItemStack.list(Items.lead, 5, Items.silicon, 300);
        r.mission = "go";
        r.ambientLight.set(0.25f, 0.5f, 0.75f, 0.125f);
        r.waveSpacing = 123.456f;
        r.unitCap = 42;
        r.fog = true;
        String s = JsonIO.write(r);
        System.out.println(s);

        Rules back = JsonIO.read(Rules.class, s);
        System.out.println(JsonIO.write(back));
        System.out.println(back.unitHealth(Team.derelict) + " " + back.unitHealth(Team.sharded) + " " + back.buildRadius(Team.derelict) + " " + back.buildRadius(Team.green));
    }
}

import arc.math.geom.*;
import arc.util.io.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.abilities.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.io.*;
import mindustry.type.*;

import java.io.*;

/** TypeIO serializers of unit state: abilities, mounts, statuses, items, tiles, teams, vectors, plans, stances, commands. */
public class TypeIOUnitsOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    static ByteArrayOutputStream bo;
    static Writes w(){ bo = new ByteArrayOutputStream(); return new Writes(new DataOutputStream(bo)); }
    static Reads r(){ return new Reads(new DataInputStream(new ByteArrayInputStream(bo.toByteArray()))); }
    static String f(float v){ return Float.toString(v); }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();

        //abilities
        UnitType mace = UnitTypes.mace;
        Ability[] ab = new Ability[UnitTypes.nova.abilities.size];
        for(int i = 0; i < ab.length; i++){ ab[i] = UnitTypes.nova.abilities.get(i).copy(); ab[i].data = i * 1.5f + 0.25f; }
        Writes w = w();
        TypeIO.writeAbilities(w, ab);
        System.out.println("abilities " + ab.length + " " + hex(bo.toByteArray()));
        Ability[] back = TypeIO.readAbilities(r(), new Ability[0]);
        StringBuilder s = new StringBuilder("read-abilities " + back.length);
        for(var a : back) s.append(' ').append(a.getClass().getSimpleName()).append('=').append(f(a.data));
        System.out.println(s);
        Ability[] same = new Ability[ab.length];
        for(int i = 0; i < ab.length; i++) same[i] = UnitTypes.nova.abilities.get(i).copy();
        back = TypeIO.readAbilities(r(), same);
        s = new StringBuilder("read-abilities-same " + (back == same));
        for(var a : back) s.append(' ').append(f(a.data));
        System.out.println(s);

        //mounts
        Unit u = MechUnit.create();
        u.setType(UnitTypes.scepter);
        WeaponMount[] mounts = u.mounts;
        for(int i = 0; i < mounts.length; i++){ mounts[i].aimX = i * 3f; mounts[i].aimY = -i; mounts[i].shoot = i % 2 == 0; mounts[i].rotate = i % 3 == 0; }
        w = w();
        TypeIO.writeMounts(w, mounts);
        System.out.println("mounts " + mounts.length + " " + hex(bo.toByteArray()));
        Unit u2 = MechUnit.create();
        u2.setType(UnitTypes.scepter);
        TypeIO.readMounts(r(), u2.mounts);
        s = new StringBuilder("read-mounts");
        for(var m : u2.mounts) s.append(' ').append(f(m.aimX)).append(',').append(f(m.aimY)).append(',').append(m.shoot).append(',').append(m.rotate);
        System.out.println(s);

        //statuses
        StatusEntry e1 = new StatusEntry().set(StatusEffects.burning, 123.5f);
        StatusEntry e2 = new StatusEntry().set(StatusEffects.dynamic, Float.POSITIVE_INFINITY);
        e2.speedMultiplier = 2f; e2.armorOverride = 4f; e2.dragMultiplier = 0.5f;
        StatusEntry e3 = new StatusEntry().set(StatusEffects.dynamic, 10f);
        w = w();
        for(var e : new StatusEntry[]{e1, e2, e3}) TypeIO.writeStatus(w, e);
        System.out.println("statuses " + hex(bo.toByteArray()));
        Reads rd = r();
        for(int i = 0; i < 3; i++){
            var e = TypeIO.readStatus(rd);
            System.out.println("read-status " + e.effect.name + " " + f(e.time) + " " + f(e.damageMultiplier) + " " + f(e.healthMultiplier) + " " + f(e.speedMultiplier) + " "
                + f(e.reloadMultiplier) + " " + f(e.buildSpeedMultiplier) + " " + f(e.dragMultiplier) + " " + f(e.armorOverride));
        }

        //items, item, tile, team, vec2, stance, command, block, unit type, color
        w = w();
        TypeIO.writeItems(w, new ItemStack(Items.silicon, 12));
        TypeIO.writeItem(w, null);
        TypeIO.writeItem(w, Items.thorium);
        TypeIO.writeTile(w, null);
        TypeIO.writeTeam(w, Team.crux);
        TypeIO.writeTeam(w, null);
        TypeIO.writeVec2(w, new Vec2(1.5f, -2f));
        TypeIO.writeVec2(w, null);
        TypeIO.writeStance(w, UnitStance.holdFire);
        TypeIO.writeStance(w, null);
        TypeIO.writeCommand(w, UnitCommand.rebuildCommand);
        TypeIO.writeCommand(w, null);
        TypeIO.writeBlock(w, Blocks.duo);
        TypeIO.writeBlock(w, null);
        TypeIO.writeUnitType(w, UnitTypes.poly);
        TypeIO.writeColor(w, new arc.graphics.Color(0.25f, 0.5f, 0.75f, 1f));
        TypeIO.writeEntity(w, null);
        TypeIO.writeBuilding(w, null);
        System.out.println("misc " + hex(bo.toByteArray()));
        rd = r();
        ItemStack st = new ItemStack(Items.copper, 1);
        TypeIO.readItems(rd, st);
        System.out.println("read-misc " + st.item.name + " " + st.amount + " " + TypeIO.readItem(rd) + " " + TypeIO.readItem(rd).name + " " + TypeIO.readTile(rd)
            + " " + TypeIO.readTeam(rd).id + " " + TypeIO.readTeam(rd).id + " " + TypeIO.readVec2(rd) + " " + TypeIO.readVec2(rd) + " " + TypeIO.readStance(rd).name
            + " " + TypeIO.readStance(rd).name + " " + TypeIO.readCommand(rd).name + " " + TypeIO.readCommand(rd) + " " + TypeIO.readBlock(rd).name + " " + TypeIO.readBlock(rd)
            + " " + TypeIO.readUnitType(rd).name + " " + TypeIO.readColor(rd) + " " + TypeIO.readEntity(rd) + " " + TypeIO.readBuilding(rd));

        //plans (written only: reading needs world tiles)
        BuildPlan p1 = new BuildPlan(3, 4, 1, Blocks.conveyor);
        BuildPlan p2 = new BuildPlan(5, 6, 2, Blocks.sorter, Items.copper);
        BuildPlan p3 = new BuildPlan(); p3.x = 7; p3.y = -2; p3.breaking = true; p3.rotation = -1;
        w = w();
        TypeIO.writePlans(w, new BuildPlan[]{p1, p2, p3});
        TypeIO.writePlans(w, null);
        System.out.println("plans " + hex(bo.toByteArray()));

        //controller: a player
        Player player = Player.create();
        w = w();
        TypeIO.writeController(w, player);
        System.out.println("controller " + hex(bo.toByteArray()).substring(0, 2));
    }
}

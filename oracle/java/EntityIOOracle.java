import arc.graphics.*;
import arc.util.io.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;

import java.io.*;

/** Generated entity IO (EntityIO): write() and writeSync() bytes of units of several entity classes and a player. */
public class EntityIOOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    static void dump(String name, Entityc e){
        var bo = new ByteArrayOutputStream();
        e.write(new Writes(new DataOutputStream(bo)));
        System.out.println(name + " write " + hex(bo.toByteArray()));
        if(e instanceof Syncc s){
            bo = new ByteArrayOutputStream();
            s.writeSync(new Writes(new DataOutputStream(bo)));
            System.out.println(name + " sync " + hex(bo.toByteArray()));
        }
    }

    static void setup(Unit u, UnitType type, float x){
        u.team = Team.crux;
        u.setType(type);
        //CommandAI (written with its state) is not ported: an AI written as the default type (2)
        u.controller(new mindustry.ai.types.GroundAI());
        u.set(x, -3f);
        u.rotation = 45f;
        u.health = 50f;
        u.shield = 3f;
        u.elevation = type.flying ? 1f : 0f;
        u.vel.set(0.5f, -0.25f);
        u.flag = 2.5;
        u.spawnedByCore = true;
        u.stack.set(Items.silicon, 3);
        u.apply(StatusEffects.burning, 100f);
        u.statusSpeed(2f);
        u.aim(10f, 20f);
        u.isShooting = true;
        u.updateBuilding = false;
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();

        Unit flare = UnitEntity.create();
        setup(flare, UnitTypes.flare, 12.5f);
        dump("flare", flare);

        MechUnit dagger = MechUnit.create();
        setup(dagger, UnitTypes.dagger, 7f);
        dagger.baseRotation = 30f;
        dagger.plans.add(new BuildPlan(3, 4, 1, Blocks.conveyor));
        dagger.plans.add(new BuildPlan(5, 6, 0, Blocks.sorter, Items.copper));
        dump("dagger", dagger);

        ElevationMoveUnit elude = ElevationMoveUnit.create();
        setup(elude, UnitTypes.elude, 1f);
        dump("elude", elude);

        LegsUnit atrax = LegsUnit.create();
        setup(atrax, UnitTypes.atrax, -4f);
        dump("atrax", atrax);

        Player p = Player.create();
        p.name = "abc";
        p.color.set(Color.valueOf("ff8800"));
        p.admin = true;
        p.set(8f, 9f);
        p.mouseX = 1.5f;
        p.mouseY = -2.5f;
        p.team(Team.blue);
        p.typing = true;
        p.selectedBlock = Blocks.duo;
        p.selectedRotation = 2;
        p.lastCommand = UnitCommand.mineCommand;
        dump("player", p);
    }
}

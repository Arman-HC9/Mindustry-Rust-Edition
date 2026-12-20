import arc.math.geom.*;
import arc.util.*;
import arc.util.io.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.ai.types.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.io.*;
import mindustry.logic.*;

import java.io.*;

/** Oracle for TypeIO.writeController/readController and EntityIO round-trip with AI controllers. */
public class ControllerIOOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);

        // 1. CommandAI with targetPos, unit attackTarget, command, queue, stances
        Unit targetUnit = UnitTypes.flare.create(Team.crux);
        targetUnit.id = 42;
        targetUnit.add();

        Unit cmdUnit = UnitTypes.dagger.create(Team.sharded);
        cmdUnit.set(10f, 20f);
        CommandAI cmd = new CommandAI();
        cmdUnit.controller(cmd);
        cmd.command = UnitCommand.mineCommand;
        cmd.targetPos = new Vec2(12.5f, -3.25f);
        cmd.attackTarget = targetUnit;
        cmd.commandQueue.add(targetUnit);
        cmd.commandQueue.add(new Vec2(99f, 88f));
        cmd.setStance(UnitStance.patrol);
        cmd.setStance(UnitStance.ram);

        var bo = new ByteArrayOutputStream();
        TypeIO.writeController(new Writes(new DataOutputStream(bo)), cmd);
        byte[] cmdBytes = bo.toByteArray();
        System.out.println("CMD write " + hex(cmdBytes));

        UnitController readBack = TypeIO.readController(new Reads(new DataInputStream(new ByteArrayInputStream(cmdBytes))), null);
        CommandAI rcmd = (CommandAI)readBack;
        rcmd.afterRead(cmdUnit);
        System.out.println("CMD read cmd=" + rcmd.command.name
            + " tp=" + rcmd.targetPos.x + "," + rcmd.targetPos.y
            + " q=" + rcmd.commandQueue.size
            + " patrol=" + rcmd.hasStance(UnitStance.patrol)
            + " ram=" + rcmd.hasStance(UnitStance.ram)
            + " target=" + (rcmd.attackTarget == null ? "null" : ((Unit)rcmd.attackTarget).id));

        // 2. AssemblerAI
        bo = new ByteArrayOutputStream();
        TypeIO.writeController(new Writes(new DataOutputStream(bo)), new AssemblerAI());
        byte[] asmBytes = bo.toByteArray();
        System.out.println("ASM write " + hex(asmBytes));
        System.out.println("ASM read " + TypeIO.readController(new Reads(new DataInputStream(new ByteArrayInputStream(asmBytes))), null).getClass().getSimpleName());

        // 3. GroundAI fallback
        bo = new ByteArrayOutputStream();
        TypeIO.writeController(new Writes(new DataOutputStream(bo)), new GroundAI());
        byte[] gndBytes = bo.toByteArray();
        System.out.println("GND write " + hex(gndBytes));
        System.out.println("GND read " + TypeIO.readController(new Reads(new DataInputStream(new ByteArrayInputStream(gndBytes))), null).getClass().getSimpleName());

        // 4. Full EntityIO write + read on flare with CommandAI
        Unit full = UnitTypes.flare.create(Team.sharded);
        full.set(30f, 40f);
        CommandAI fullCmd = new CommandAI();
        full.controller(fullCmd);
        fullCmd.command = UnitCommand.assistCommand;
        fullCmd.targetPos = new Vec2(5f, 6f);
        fullCmd.setStance(UnitStance.boost);

        bo = new ByteArrayOutputStream();
        full.write(new Writes(new DataOutputStream(bo)));
        byte[] fullBytes = bo.toByteArray();
        System.out.println("FULL write " + hex(fullBytes));

        Unit fullRead = (Unit)EntityMapping.map(full.classId()).get();
        fullRead.read(new Reads(new DataInputStream(new ByteArrayInputStream(fullBytes))));
        CommandAI fullReadCmd = (CommandAI)fullRead.controller();
        System.out.println("FULL read x=" + fullRead.x + " y=" + fullRead.y
            + " cmd=" + fullReadCmd.command.name
            + " boost=" + fullReadCmd.hasStance(UnitStance.boost));
    }
}

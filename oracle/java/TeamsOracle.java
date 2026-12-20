import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;

/** Teams/TeamData: unit counts through Unit.add/remove, updateTeamStats (units, by type, bosses, present), clusters, AI flags. */
public class TeamsOracle{
    static void print(String step){
        StringBuilder s = new StringBuilder(step + ":");
        for(Team t : new Team[]{Team.sharded, Team.crux, Team.malis}){
            var d = t.data();
            s.append(' ').append(t.name).append("[count=").append(d.unitCount).append(" flare=").append(d.countType(UnitTypes.flare))
                .append(" dagger=").append(d.countType(UnitTypes.dagger)).append(" units=").append(d.units.size)
                .append(" byType=").append(d.getUnits(UnitTypes.dagger) == null ? "null" : d.getUnits(UnitTypes.dagger).size)
                .append(" active=").append(d.active()).append(" ai=").append(t.isAI()).append(" onlyAi=").append(t.isOnlyAI()).append(']');
        }
        s.append(" bosses=").append(Vars.state.teams.bosses.size).append(" present=");
        for(var p : Vars.state.teams.present) s.append(p.team.name).append(',');
        s.append(" active=");
        for(var p : Vars.state.teams.active) s.append(p.team.name).append(',');
        System.out.println(s);
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);
        Time.time = 50f;

        print("start");
        Unit[] units = new Unit[6];
        for(int i = 0; i < units.length; i++){
            Unit u = i % 2 == 0 ? UnitEntity.create() : MechUnit.create();
            u.team = Team.crux;
            u.setType(i % 2 == 0 ? UnitTypes.flare : UnitTypes.dagger);
            u.controller(new mindustry.ai.types.GroundAI());
            u.set(i * 40f, i * 25f);
            u.elevation = i % 2 == 0 ? 1f : 0f;
            units[i] = u;
        }
        units[1].apply(StatusEffects.boss);
        for(Unit u : units) u.add();
        print("added");
        Vars.state.teams.updateTeamStats();
        print("stats");
        var d = Team.crux.data();
        System.out.println("clusters " + d.getClustered(0f, 0f) + " " + d.getClustered(40f, 25f) + " " + d.getClustered(120f, 75f) + " " + d.getClustered(200f, 125f));
        units[3].remove();
        units[0].remove();
        print("removed");
        Vars.state.rules.waves = true;
        Vars.state.teams.updateActive(Team.malis);
        Vars.state.teams.updateTeamStats();
        print("waves");
        d.updateCount(UnitTypes.flare, -10);
        print("negative");
        System.out.println("interact " + Vars.state.teams.canInteract(Team.sharded, Team.derelict) + " " + Vars.state.teams.canInteract(Team.sharded, Team.crux)
            + " core=" + Vars.state.teams.closestCore(0f, 0f, Team.crux) + " enemy=" + Vars.state.teams.closestEnemyCore(0f, 0f, Team.sharded));
    }
}

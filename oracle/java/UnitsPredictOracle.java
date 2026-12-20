import arc.math.geom.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.ai.types.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;

/** Oracle for Predict, Units, UnitSorts, UnitType.create/createController and AIController movement. */
public class UnitsPredictOracle{
    static String fmt(float f){
        return Float.toString(f == 0f ? 0f : f);
    }

    static String fmtVec(Vec2 v){
        return fmt(v.x) + "," + fmt(v.y);
    }

    static String ctrlName(UnitController c){
        return c == null ? "null" : c.getClass().getSimpleName();
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);
        Time.delta = 1f;
        Time.time = 100f;

        // 1. Predict
        System.out.println("P0 " + fmtVec(Predict.intercept(0f, 0f, 100f, 0f, 0f, 0f, 5f)));
        System.out.println("P1 " + fmtVec(Predict.intercept(10f, 20f, 110f, 70f, 1.5f, -0.75f, 8f)));
        System.out.println("P2 " + fmtVec(Predict.intercept(0f, 0f, 50f, 25f, 10f, 0f, 10f)));
        System.out.println("P3 " + fmtVec(Predict.intercept(0f, 0f, 50f, 25f, 20f, 0f, 5f)));

        Unit u1 = UnitTypes.flare.create(Team.sharded);
        u1.set(10f, 20f);
        u1.updateLastPosition();
        u1.set(12f, 21f);
        u1.updateLastPosition();

        Unit u2 = UnitTypes.dagger.create(Team.crux);
        u2.set(60f, 40f);
        u2.updateLastPosition();
        u2.set(61f, 38f);
        u2.updateLastPosition();

        System.out.println("P4 " + fmtVec(Predict.intercept(u1, u2, UnitTypes.flare.weapons.first().bullet)));
        System.out.println("P5 " + fmtVec(Predict.intercept((Hitboxc)u1, (Hitboxc)u2, 6f)));

        // 2. UnitType.create / createController
        Vars.state.rules.waves = true;
        Vars.state.rules.waveTeam = Team.crux;
        UnitType[] types = {UnitTypes.flare, UnitTypes.dagger, UnitTypes.crawler, UnitTypes.oct, UnitTypes.alpha, UnitTypes.quell, UnitTypes.elude};
        for(UnitType ut : types){
            Unit us = ut.create(Team.sharded);
            Unit uc = ut.create(Team.crux);
            System.out.println("C " + ut.name + " sharded=" + ctrlName(us.controller()) + " crux=" + ctrlName(uc.controller())
                + " elev=" + fmt(us.elevation) + " hp=" + fmt(us.health));
        }

        // 3. Units & UnitSorts
        Unit f1 = UnitTypes.flare.create(Team.crux);
        f1.set(100f, 100f);
        f1.armor = 2f; f1.shield = 10f; f1.add();

        Unit d1 = UnitTypes.dagger.create(Team.crux);
        d1.set(130f, 110f);
        d1.armor = 5f; d1.shield = 2f; d1.add();

        Unit m1 = UnitTypes.mace.create(Team.crux);
        m1.set(80f, 90f);
        m1.armor = 8f; m1.shield = 20f; m1.add();

        Unit s1 = UnitTypes.flare.create(Team.sharded);
        s1.set(95f, 95f);
        Vars.state.rules.unitCap = 10;
        s1.add();

        Vars.state.teams.updateTeamStats();

        System.out.println("CAP sharded=" + Units.getCap(Team.sharded) + " " + Units.getStringCap(Team.sharded)
            + " crux=" + Units.getCap(Team.crux) + " " + Units.getStringCap(Team.crux));
        System.out.println("CAN sharded=" + Units.canCreate(Team.sharded, UnitTypes.flare)
            + " crux=" + Units.canCreate(Team.crux, UnitTypes.flare));
        System.out.println("INV s1=" + Units.invalidateTarget(s1, Team.sharded, 0f, 0f)
            + " f1=" + Units.invalidateTarget(f1, Team.sharded, 0f, 0f)
            + " range=" + Units.invalidateTarget(f1, Team.sharded, 0f, 0f, 50f));
        System.out.println("CE " + Units.closestEnemy(Team.sharded, 95f, 95f, 200f, u -> true).type.name);
        System.out.println("CNT " + Units.count(70f, 80f, 100f, 100f, u -> true)
            + " ANY " + Units.any(70f, 80f, 100f, 100f, u -> true)
            + " NEAR " + Units.nearEnemy(Team.sharded, 70f, 80f, 100f, 100f));

        Units.Sortf[] sorts = {
            UnitSorts.closest, UnitSorts.farthest, UnitSorts.strongest, UnitSorts.weakest,
            UnitSorts.mostArmor, UnitSorts.leastArmor, UnitSorts.mostShield, UnitSorts.leastShield, UnitSorts.grouped
        };
        for(int i = 0; i < sorts.length; i++){
            Unit best = Units.bestEnemy(Team.sharded, 95f, 95f, 200f, u -> true, sorts[i]);
            System.out.println("SORT" + i + " " + (best == null ? "null" : best.type.name));
        }

        // 4. AIController movement
        Unit runner = UnitTypes.flare.create(Team.sharded);
        runner.set(50f, 50f);
        runner.rotation = 0f;
        AIController ai = new FlyingAI();
        runner.controller(ai);
        ai.moveTo(new Vec2(150f, 100f), 20f);
        runner.updateBoosting(false);
        System.out.println("MOVE vel=" + fmtVec(runner.vel) + " rot=" + fmt(runner.rotation));
        ai.circle(new Vec2(50f, 50f), 40f);
        System.out.println("CIRCLE vel=" + fmtVec(runner.vel));
    }
}

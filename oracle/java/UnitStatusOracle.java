import arc.util.*;
import arc.struct.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;

/** A flare unit: status effects (apply, transitions, dynamic status, removal, colors) and damage (shield, armor). */
public class UnitStatusOracle{
    static Unit unit;

    static String f(float v){ return Float.toString(v); }

    @SuppressWarnings("unchecked")
    static Seq<StatusEntry> statuses(){
        try{
            var field = UnitEntity.class.getDeclaredField("statuses");
            field.setAccessible(true);
            return (Seq<StatusEntry>)field.get(unit);
        }catch(Exception e){
            throw new RuntimeException(e);
        }
    }

    static void print(String step){
        StringBuilder s = new StringBuilder(step).append(':');
        for(var e : statuses()) s.append(' ').append(e.effect.name).append('=').append(f(e.time));
        s.append(" | health=").append(f(unit.health)).append(" shield=").append(f(unit.shield)).append(" hit=").append(f(unit.hitTime))
            .append(" dead=").append(unit.dead);
        System.out.println(s);
    }

    static void flags(String step){
        System.out.println(step + ": speed=" + f(unit.speedMultiplier) + " dmg=" + f(unit.damageMultiplier) + " hp=" + f(unit.healthMultiplier)
            + " reload=" + f(unit.reloadMultiplier) + " build=" + f(unit.buildSpeedMultiplier) + " drag=" + f(unit.dragMultiplier)
            + " armor=" + f(unit.armorOverride) + " disarmed=" + unit.disarmed + " color=" + unit.statusColor());
        StringBuilder s = new StringBuilder("  has:");
        for(StatusEffect e : Vars.content.statusEffects()) if(unit.hasEffect(e)) s.append(' ').append(e.name);
        System.out.println(s);
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        Vars.state = new GameState();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load();
        for(var s : Vars.content.statusEffects()) s.init();
        Time.delta = 1f;

        unit = UnitTypes.flare.create(Team.sharded);
        print("created");
        unit.apply(StatusEffects.burning, 100f); print("burning100");
        unit.apply(StatusEffects.burning, 60f); print("burning60");
        unit.apply(StatusEffects.wet, 50f); print("wet50");
        unit.apply(StatusEffects.wet, 200f); print("wet200");
        unit.apply(StatusEffects.shocked, 10f); print("shocked");
        unit.apply(StatusEffects.tarred, 120f); print("tarred");
        unit.apply(StatusEffects.melting, 30f); print("melting");
        unit.apply(StatusEffects.none, 30f); print("none");
        unit.apply(StatusEffects.boss); print("boss");
        System.out.println("isBoss=" + unit.isBoss() + " immune=" + unit.isImmune(StatusEffects.wet) + " dur=" + f(unit.getDuration(StatusEffects.tarred)) + " " + f(unit.getDuration(StatusEffects.wet)));
        unit.statusSpeed(2.5f); unit.statusArmor(3f); unit.statusDamageMultiplier(1.5f); unit.statusReloadMultiplier(0.5f);
        unit.statusMaxHealth(140f); unit.statusDrag(0.5f); unit.statusBuildSpeed(2f);
        print("dynamic");
        flags("before-update");
        unit.setDuration(StatusEffects.wet, 0f); print("unwet");
        unit.setDuration(StatusEffects.tarred, 7f); print("tarred7");
        unit.unapply(StatusEffects.melting); print("unmelt");

        unit.health = 70f; unit.shield = 20f; unit.hitTime = 0f;
        unit.damage(5f); print("dmg5");
        unit.damage(30f); print("dmg30");
        unit.armor = 4f;
        unit.damagePierce(3f, false); print("pierce3");
        unit.damageArmorMult(10f, 2f, true); print("armormult");
        unit.statusArmor(-1f);
        unit.damage(8f); print("armor4");
        unit.clearStatuses(); print("cleared");
    }
}

import arc.struct.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.type.*;

/** StatusEffects.load(): fields of every effect, and the affinity/opposite sets after init() (sorted by id). */
public class StatusEffectsOracle{
    static String names(ObjectSet<StatusEffect> set){
        return set.toSeq().sort().toString(",", e -> e.name);
    }

    public static void main(String[] args){
        Vars.content = new ContentLoader();
        StatusEffects.load();
        Seq<StatusEffect> all = Vars.content.statusEffects();
        for(StatusEffect e : all) e.init();
        for(StatusEffect e : all){
            System.out.println(e.id + " " + e.name + " " + e.damageMultiplier + " " + e.healthMultiplier + " " + e.speedMultiplier + " "
            + e.reloadMultiplier + " " + e.buildSpeedMultiplier + " " + e.dragMultiplier + " " + e.transitionDamage + " " + e.disarm + " "
            + e.damage + " " + e.intervalDamageTime + " " + e.intervalDamage + " " + e.intervalDamagePierce + " " + e.effectChance + " "
            + e.permanent + " " + e.reactive + " " + e.dynamic + " " + e.show + " " + e.color + " " + e.effect.id + " " + e.applyEffect.id + " "
            + e.applyColor + " " + e.outline + " " + e.allDatabaseTabs + " [" + names(e.affinities) + "] [" + names(e.opposites) + "]");
        }
    }
}

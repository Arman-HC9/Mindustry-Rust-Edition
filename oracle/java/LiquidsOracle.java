import arc.struct.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.type.*;

/** Liquids.load() after StatusEffects.load(): fields before and after init(). */
public class LiquidsOracle{
    static void print(Liquid l){
        Seq<Liquid> stay = l.canStayOn.toSeq().sort();
        String s = l.id + " " + l.name + " " + l.gas + " " + l.color + " " + l.gasColor + " " + l.barColor + " " + l.lightColor + " "
        + l.flammability + " " + l.temperature + " " + l.heatCapacity + " " + l.viscosity + " " + l.explosiveness + " " + l.blockReactive + " "
        + l.coolant + " " + l.moveThroughBlocks + " " + l.incinerable + " " + (l.effect == null ? "null" : l.effect.name) + " "
        + l.particleEffect.id + " " + l.particleSpacing + " " + l.boilPoint + " " + l.capPuddles + " " + l.vaporEffect.id + " " + l.hidden
        + " [" + stay.toString(",", x -> x.name) + "]";
        if(l instanceof CellLiquid c){
            s += " cell " + c.colorFrom + " " + c.colorTo + " " + c.cells + " " + (c.spreadTarget == null ? "null" : c.spreadTarget.name) + " "
            + c.maxSpread + " " + c.spreadConversion + " " + c.spreadDamage + " " + c.removeScaling;
        }
        System.out.println(s);
    }

    public static void main(String[] args){
        Vars.content = new ContentLoader();
        StatusEffects.load();
        Liquids.load();
        for(Liquid l : Vars.content.liquids()) print(l);
        for(Liquid l : Vars.content.liquids()) l.init();
        System.out.println("init");
        for(Liquid l : Vars.content.liquids()) print(l);
    }
}

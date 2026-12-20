import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.ctype.*;

/** UnitCommand.loadAll and UnitStance.loadAll (after Items), then init() of every stance: ids, fields, bits. */
public class UnitCommandsOracle{
    public static void main(String[] args){
        Vars.content = new ContentLoader();
        Items.load();
        UnitCommand.loadAll();
        UnitStance.loadAll();
        for(Content c : Vars.content.getBy(ContentType.unitStance)) c.init();
        for(Content c : Vars.content.getBy(ContentType.unitCommand)){
            UnitCommand u = (UnitCommand)c;
            StringBuilder ex = new StringBuilder();
            for(UnitStance s : u.extraStances) ex.append(s.name).append(',');
            System.out.println(u.id + " " + u + " " + u.icon + " " + u.switchToMove + u.drawTarget + u.resetTarget + u.snapToBuilding + u.exactArrival + u.refreshOnSelect
                + " " + (u.keybind == null ? "null" : u.keybind.name) + " [" + ex + "] " + (int)u.getEmoji());
        }
        for(Content c : Vars.content.getBy(ContentType.unitStance)){
            UnitStance s = (UnitStance)c;
            StringBuilder b = new StringBuilder();
            for(int i = 0; i < 40; i++) b.append(s.incompatibleStanceBits.get(i) ? '1' : '0');
            b.append(' ');
            for(int i = 0; i < 12; i++) b.append(s.incompatibleCommandBits.get(i) ? '1' : '0');
            System.out.println(s.id + " " + s + " " + s.icon + " " + s.toggle + " " + (s.keybind == null ? "null" : s.keybind.name) + " " + b + " " + (s.getClass().isAnonymousClass() ? s.getClass().getSuperclass() : s.getClass()).getSimpleName()
                + " " + s.isCompatible(UnitCommand.repairCommand) + " " + (int)s.getEmoji());
        }
    }
}

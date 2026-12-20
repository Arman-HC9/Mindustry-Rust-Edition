import mindustry.logic.*;

/** Names, ordinals and params of the small logic enums. */
public class LogicEnumsOracle{
    static void p(Enum<?>[] vals){
        StringBuilder s = new StringBuilder(vals[0].getClass().getSimpleName());
        for(Enum<?> v : vals) s.append(' ').append(v.ordinal()).append(':').append(v.name());
        System.out.println(s);
    }
    public static void main(String[] args){
        p(FetchType.values()); p(QueryType.values()); p(QueryShape.values()); p(MessageType.values()); p(TileLayer.values());
        p(CutsceneAction.values()); p(LLocate.values()); p(LMarkerControl.values()); p(LUnitControl.values()); p(LogicRule.values());
        for(LMarkerControl c : LMarkerControl.all) System.out.println(c.name() + " " + String.join(",", c.params));
        for(LUnitControl c : LUnitControl.all) System.out.println(c.name() + " " + String.join(",", c.params));
    }
}

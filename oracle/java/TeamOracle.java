import arc.graphics.*;
import arc.math.*;
import mindustry.game.*;

/** mindustry.game.Team: the 256 teams created by the class initializer (colors from Mathf.rand) and their palettes. */
public class TeamOracle{
    public static void main(String[] args){
        StringBuilder out = new StringBuilder();
        for(Team t : Team.all){
            out.append(t.id).append(' ').append(t.name).append(' ').append(t.color).append(' ')
            .append(t.palettei[0]).append(' ').append(t.palettei[1]).append(' ').append(t.palettei[2]).append(' ')
            .append(t.hasPalette).append(' ').append(t.ignoreUnitCap).append('\n');
        }
        out.append("baseTeams");
        for(Team t : Team.baseTeams) out.append(' ').append(t.name);
        out.append('\n').append("get ").append(Team.get(-1).name).append(' ').append(Team.get(258).name).append('\n');
        System.out.print(out);
    }
}

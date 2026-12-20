import arc.*;
import arc.math.geom.*;
import arc.struct.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.content.TechTree.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.game.*;
import mindustry.game.Objectives.*;
import mindustry.type.*;

/** Planets, sector presets, sector submissions, tech trees (createBaseContent), planet init, sector rects and base coverage. */
public class CampaignOracle{
    static String f(float v){ return Float.toString(v); }

    static String v3(Vec3 v){ return f(v.x) + "," + f(v.y) + "," + f(v.z); }

    static String name(UnlockableContent c){ return c == null ? "null" : c.getContentType() + ":" + c.name; }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        Vars.content.createBaseContent();
        Core.settings = new arc.Settings();

        for(Planet p : Vars.content.planets()) p.init();

        for(Planet p : Vars.content.planets()){
            System.out.println("planet " + p.name + " id=" + p.id + " parent=" + (p.parent == null ? "null" : p.parent.name) + " radius=" + f(p.radius) + " orbitRadius=" + f(p.orbitRadius)
                + " totalRadius=" + f(p.totalRadius) + " orbitTime=" + f(p.orbitTime) + " orbitOffset=" + f(p.orbitOffset) + " sectors=" + p.sectors.size + " approx=" + f(p.sectorApproxRadius)
                + " children=" + p.children.size + " solar=" + p.solarSystem.name + " env=" + p.defaultEnv + " start=" + p.startSector + " clip=" + f(p.clipRadius) + " core=" + p.defaultCore.name
                + " gen=" + (p.generator == null ? "null" : p.generator.getClass().getSimpleName()) + " tech=" + (p.techTree == null ? "null" : p.techTree.content.name) + " vanilla=" + p.allowCampaignRules
                + " unlocked=" + p.alwaysUnlocked);
            for(int i = 0; i < p.sectors.size; i++){
                Sector s = p.sectors.get(i);
                String line = "sector " + p.name + "#" + s.id + " tile=" + s.tile.id + " edges=" + s.tile.edgeCount + " v=" + v3(s.tile.v) + " threat=" + f(s.threat) + " enemy=" + s.generateEnemyBase
                    + " preset=" + (s.preset == null ? "null" : s.preset.name) + " shield=" + (s.shieldTarget == null ? "null" : s.shieldTarget.id) + " size=" + s.getSize();
                if(s.tile.corners.length > 0) line += " rect=" + f(s.rect.radius) + "," + f(s.rect.rotation) + "," + v3(s.rect.center) + "," + v3(s.rect.top) + "," + v3(s.rect.right) + " plane=" + f(s.plane.d);
                if(i % 7 == 0 || s.preset != null || s.generateEnemyBase || p.sectors.size < 5) System.out.println(line);
            }
        }

        for(SectorPreset p : Vars.content.sectors()){
            System.out.println("preset " + p.name + " id=" + p.id + " planet=" + p.planet.name + " sector=" + p.sector.id + " orig=" + p.originalPosition + " diff=" + f(p.difficulty) + " wave=" + p.captureWave
                + " req=" + p.requireUnlock + " hidden=" + p.showHidden + " last=" + p.isLastSector + " alwaysUnlocked=" + p.alwaysUnlocked + " credit=" + p.credit + " loadout=" + p.addStartingItems + " override=" + p.overrideLaunchDefaults
                + " nolight=" + p.noLighting + " attackAfter=" + p.attackAfterWaves + " startMult=" + f(p.startWaveTimeMultiplier) + " shields=" + p.shieldSectors.size + " file=" + p.generator.map);
        }

        System.out.println("tree all=" + TechTree.all.size + " roots=" + TechTree.roots.size);
        for(TechNode n : TechTree.all){
            StringBuilder s = new StringBuilder("node " + name(n.content) + " depth=" + n.depth + " parent=" + (n.parent == null ? "null" : n.parent.content.name) + " root=" + (n.rootNode == null ? "null" : n.rootNode.content.name)
                + " name=" + n.name + " req=" + n.requiresUnlock + " planet=" + (n.planet == null ? "null" : n.planet.name) + " children=" + n.children.size + " items=");
            for(ItemStack st : n.requirements) s.append(st.item.name).append('x').append(st.amount).append(',');
            s.append(" obj=");
            for(Objective o : n.objectives) s.append(o).append(';');
            System.out.println(s);
        }

        for(Content cc : Vars.content.getBy(ContentType.block)){
            UnlockableContent c = (UnlockableContent)cc;
            if(c.techNode != null && c.techNodes.size > 1) System.out.println("multi " + c.name + " " + c.techNodes.size);
        }
        for(Seq<Content> list : new Seq[]{Vars.content.getBy(ContentType.block), Vars.content.getBy(ContentType.unit), Vars.content.getBy(ContentType.item), Vars.content.getBy(ContentType.liquid)}){
            for(Content c : list){
                UnlockableContent u = (UnlockableContent)c;
                if(u.shownPlanets.size > 0 || u.databaseTabs.size > 0) System.out.println("shown " + u.name + " planets=" + u.shownPlanets.size + " tabs=" + u.databaseTabs.size + " tab0=" + (u.databaseTabs.size > 0 ? u.databaseTabs.first().name : "-"));
            }
        }
    }
}

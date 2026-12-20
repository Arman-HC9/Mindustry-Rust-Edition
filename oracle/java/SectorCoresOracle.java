import arc.*;
import arc.util.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;
import mindustry.world.*;

import static mindustry.Vars.*;

/** Sector maps generated like ApplicationTests.testSectorValidity: the cores of the sharded team after generation. */
public class SectorCoresOracle{
    public static void main(String[] args) throws Exception{
        Log.useColors = false;
        Core.files = new arc.mock.MockFiles();
        Core.settings = new arc.Settings();
        Core.app = new arc.mock.MockApplication();
        Core.settings.setDataDirectory(new arc.files.Fi(System.getProperty("java.io.tmpdir") + "/sector_cores_oracle"));
        headless = true;
        net = new mindustry.net.Net(null);
        Vars.init();
        content.createBaseContent();
        logic = new Logic();
        netServer = new NetServer();
        content.init();

        {
            var map = maps.loadInternalMap("serpulo/taintedWoods");
            Runnable count = () -> { int n = 0; int blocks = 0; for(Tile t : world.tiles){ if(t.build instanceof mindustry.world.blocks.storage.CoreBlock.CoreBuild && t.isCenter()) n++; if(t.block() instanceof mindustry.world.blocks.storage.CoreBlock && t.isCenter()) blocks++; } System.out.println("  core tiles: " + n + " blocks " + blocks); };
            Events.on(mindustry.game.EventType.WorldLoadEndEvent.class, e -> { System.out.print("WorldLoadEnd"); count.run(); });
            Events.on(mindustry.game.EventType.WorldLoadEvent.class, e -> { System.out.print("WorldLoad"); count.run(); });
            Events.on(mindustry.game.EventType.TileChangeEvent.class, e -> {
                if((e.tile.x == 170 && e.tile.y == 231) || (e.tile.x == 207 && e.tile.y == 194)){
                    System.out.println("tilechange " + e.tile.x + "," + e.tile.y + " -> " + e.tile.block().name);
                    if(e.tile.block() == mindustry.content.Blocks.air) new Throwable().printStackTrace(System.out);
                }
            });
            world.loadMap(map);
            StringBuilder sb = new StringBuilder("plain taintedWoods cores=" + Team.sharded.cores().size + ":");
            for(var c : Team.sharded.cores()) sb.append(" ").append(c.tile.x).append(",").append(c.tile.y).append("/").append(c.block.name);
            System.out.println(sb);
            for(Tile t : world.tiles){ if(t.build instanceof mindustry.world.blocks.storage.CoreBlock.CoreBuild && t.isCenter()) System.out.println("  raw core " + t.x + "," + t.y + " team " + t.team().id + " " + t.team().name + " build.team " + t.build.team.id); }
        }

        for(SectorPreset sector : content.sectors()){
            logic.reset();
            state.rules.sector = sector.sector;
            world.loadGenerator(sector.generator.map.width, sector.generator.map.height, tiles -> sector.generator.generate(tiles, new WorldParams()));
            StringBuilder sb = new StringBuilder(sector.name + " cores=" + Team.sharded.cores().size + ":");
            for(var c : Team.sharded.cores()) sb.append(" ").append(c.tile.x).append(",").append(c.tile.y).append("/").append(c.block.name);
            System.out.println(sb);
        }
    }
}

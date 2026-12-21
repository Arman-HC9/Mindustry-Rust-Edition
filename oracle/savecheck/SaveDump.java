import arc.*;
import arc.backend.headless.*;
import arc.files.*;
import arc.struct.*;
import arc.util.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.game.*;
import mindustry.entities.*;
import mindustry.gen.*;
import mindustry.io.*;
import mindustry.net.*;
import mindustry.world.*;
import mindustry.world.modules.*;
import static mindustry.Vars.*;

public class SaveDump{
    public static void main(String[] args) throws Exception{
        Log.useColors = false;
        Throwable[] err = {null};
        boolean[] done = {false};
        ApplicationCore core = new ApplicationCore(){
            @Override
            public void setup(){
                Core.settings.setDataDirectory(new Fi(System.getProperty("java.io.tmpdir") + "/savedump_data"));
                headless = true;
                net = new Net(null);
                tree = new FileTree();
                Vars.init();
                world = new World(){ @Override public float getDarkness(int x, int y){ return 0; } };
                content.createBaseContent();
                mods.loadScripts();
                content.createModContent();
                add(logic = new Logic());
                add(netServer = new NetServer());
                content.init();
            }
            @Override
            public void init(){
                super.init();
                try{
                    for(String path : args){
                        dump(path);
                    }
                }catch(Throwable t){
                    err[0] = t;
                }
                done[0] = true;
                Thread.currentThread().interrupt();
            }
        };
        new HeadlessApplication(core, t -> err[0] = t);
        while(!done[0]){
            if(err[0] != null) break;
            Thread.sleep(10);
        }
        if(err[0] != null){ err[0].printStackTrace(); }
        System.exit(0);
    }

    interface W{ void run(java.io.DataOutput o) throws java.io.IOException; }

    static String region(W w) throws java.io.IOException{
        java.io.ByteArrayOutputStream bo = new java.io.ByteArrayOutputStream();
        java.io.DataOutputStream d = new java.io.DataOutputStream(bo);
        w.run(d);
        byte[] b = bo.toByteArray();
        long h = 0;
        for(byte x : b) h = h * 31 + (x & 0xff);
        return b.length + ":" + h;
    }

    static void dump(String path){
        try{
            SaveIO.load(new Fi(path));
        }catch(Throwable t){
            System.out.println(path + ": LOAD FAILED " + t);
            return;
        }
        StringBuilder sb = new StringBuilder();
        sb.append("file ").append(new Fi(path).name()).append('\n');
        sb.append("size ").append(world.width()).append('x').append(world.height()).append('\n');
        sb.append("wave ").append(state.wave).append(" wavetime ").append(state.wavetime).append(" tick ").append(state.tick).append('\n');
        sb.append("rules ").append(JsonIO.write(state.rules).hashCode()).append('\n');
        sb.append("sector ").append(state.rules.sector == null ? "none" : state.rules.sector.planet.name + "-" + state.rules.sector.id).append('\n');
        sb.append("sectorinfo ").append(state.rules.sector == null ? "" : state.rules.sector.info.wave + "," + state.rules.sector.info.winWave + "," + state.rules.sector.info.production.size).append('\n');
        long th = 0; int builds = 0; int solid = 0;
        ObjectIntMap<String> blocks = new ObjectIntMap<>();
        long itemSum = 0, liquidSum = 0, healthSum = 0, cfgHash = 0, powerHash = 0;
        for(Tile t : world.tiles){
            th = th * 31 + t.floorID(); th = th * 31 + t.overlayID(); th = th * 31 + t.blockID(); th = th * 31 + t.data;
            if(t.build != null){
                Building b = t.build;
                if(b.tile != t) continue;
                builds++;
                blocks.increment(b.block.name);
                healthSum += (long)(b.health * 100);
                if(b.items != null){ itemSum += b.items.total(); for(int i = 0; i < content.items().size; i++) itemSum += (long)b.items.get(i) * (i + 7); }
                if(b.liquids != null){ for(int i = 0; i < content.liquids().size; i++) liquidSum += (long)(b.liquids.get(content.liquid(i)) * 100) * (i + 3); }
                if(b.power != null){ powerHash += (long)(b.power.status * 1000) + b.power.links.size * 13; }
                Object c = b.config();
                cfgHash = cfgHash * 31 + (c == null ? 0 : String.valueOf(c).hashCode()) + b.rotation + b.team.id * 17;
            }
        }
        sb.append("tiles ").append(th).append(" builds ").append(builds).append('\n');
        sb.append("items ").append(itemSum).append(" liquids ").append(liquidSum).append(" health ").append(healthSum).append(" cfg ").append(cfgHash).append(" power ").append(powerHash).append('\n');
        Seq<String> keys = new Seq<>();
        for(var e : blocks) keys.add(e.key + "=" + e.value);
        keys.sort();
        sb.append("blocks ").append(keys.toString(",")).append('\n');
        ObjectIntMap<String> units = new ObjectIntMap<>();
        long ux = 0;
        for(Unit u : Groups.unit){ units.increment(u.type.name + "@" + u.team.id); ux += (long)(u.x * 10) + (long)(u.y * 10) * 3 + (long)(u.health * 10); }
        Seq<String> uk = new Seq<>();
        for(var e : units) uk.add(e.key + "=" + e.value);
        uk.sort();
        sb.append("units ").append(uk.toString(",")).append("").append(ux).append('\n');
        sb.append("groups bullet ").append(Groups.bullet.size()).append(" weather ").append(Groups.weather.size()).append(" build ").append(Groups.build.size()).append('\n');
        StringBuilder teams = new StringBuilder();
        for(Teams.TeamData d : state.teams.getActive()){
            teams.append(d.team.id).append(":cores=").append(d.cores.size).append(",units=").append(d.units.size).append(",plans=").append(d.plans.size).append(";");
        }
        sb.append("teams ").append(teams).append('\n');
        sb.append("map ").append(state.map == null ? "null" : state.map.name()).append(" mode ").append(state.rules.waves).append(state.rules.attackMode).append(state.rules.pvp).append('\n');
        try{
            var w = SaveIO.getSaveWriter();
            sb.append("region content ").append(region(o -> w.writeContentHeader(o))).append('\n');
            sb.append("region map ").append(region(o -> w.writeMap(o))).append('\n');
            sb.append("region entities ").append(region(o -> w.writeEntities(o))).append('\n');
            sb.append("region markers ").append(region(o -> w.writeMarkers(o))).append('\n');
            sb.append("region custom ").append(region(o -> w.writeCustomChunks(o, false))).append('\n');
        }catch(Throwable t){ sb.append("region error ").append(t).append('\n'); }
        if(System.getenv("BUILD_TRACE") != null){
            for(Tile t : world.tiles){
                if(t.build != null && t.build.tile == t){
                    try{
                        java.io.ByteArrayOutputStream bo = new java.io.ByteArrayOutputStream();
                        arc.util.io.Writes wr = new arc.util.io.Writes(new java.io.DataOutputStream(bo));
                        t.build.writeAll(wr);
                        byte[] b = bo.toByteArray();
                        long h = 0; for(byte x : b) h = h * 31 + (x & 0xff);
                        sb.append("b ").append(t.x).append(' ').append(t.y).append(' ').append(t.block().name).append(' ').append(b.length).append(':').append(h).append('\n');
                    }catch(Throwable e){ sb.append("b ").append(t.x).append(' ').append(t.y).append(" error ").append(e).append('\n'); }
                }
            }
        }
        sb.append("cap ").append(Units.getCap(Team.sharded)).append(" unitcapdata ").append(Team.sharded.data().unitCap).append(" variable ").append(state.rules.unitCapVariable).append(" rulescap ").append(state.rules.unitCap).append('\n');
        System.out.println(sb);
    }
}

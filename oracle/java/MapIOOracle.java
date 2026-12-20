import arc.*;
import arc.files.*;
import arc.graphics.*;
import arc.struct.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.io.*;
import mindustry.maps.*;
import mindustry.world.*;

import java.nio.*;
import java.util.zip.*;

/** MapIO.createMap + generatePreview on real maps, colorFor and the tile image round trip. */
public class MapIOOracle{
    static String crc(Pixmap p){
        CRC32 c = new CRC32();
        ByteBuffer b = p.pixels;
        byte[] data = new byte[b.capacity()];
        b.position(0);
        b.get(data);
        c.update(data);
        return Long.toHexString(c.getValue());
    }

    public static void main(String[] args) throws Exception{
        Vars.headless = true;
        //a minimal Core.app: `post` runs the task at once, headless
        Core.app = (arc.Application)java.lang.reflect.Proxy.newProxyInstance(arc.Application.class.getClassLoader(), new Class[]{arc.Application.class}, (proxy, method, a) -> {
            if(method.getName().equals("post")) ((Runnable)a[0]).run();
            Class<?> r = method.getReturnType();
            if(method.getName().equals("isHeadless")) return true;
            if(r == boolean.class) return false;
            if(r == int.class) return 0;
            if(r == long.class) return 0L;
            if(r == float.class) return 0f;
            return null;
        });
        Core.audio = new arc.mock.MockAudio();
        Vars.content = new ContentLoader();
        Vars.content.createBaseContent();
        Core.settings = new arc.Settings();
        Vars.state = new GameState();
        Vars.world = new World();
        Vars.logic = new Logic();
        Vars.dataDirectory = new Fi("/tmp/mapio-oracle");
        Vars.assetCacheDirectory = Vars.dataDirectory.child("cache");
        Vars.assetCacheDirectory.mkdirs();
        Vars.customMapDirectory = Vars.dataDirectory.child("maps");

        String root = args.length > 0 ? args[0] : "../Mindustry-160.8/core/assets/maps"; // run from mindustry-rs/
        for(String name : new String[]{"serpulo/groundZero", "serpulo/frozenForest", "serpulo/atolls", "erekir/peaks", "default/moltenLake", "default/fork"}){
            Fi file = new Fi(root + "/" + name + ".msav");
            Map map = MapIO.createMap(file, false);
            Pixmap prev = MapIO.generatePreview(map);
            if(System.getenv("MAPIO_DUMP") != null){
                byte[] d = new byte[prev.pixels.capacity()];
                prev.pixels.position(0);
                prev.pixels.get(d);
                java.nio.file.Files.write(java.nio.file.Paths.get(System.getenv("MAPIO_DUMP"), "java-" + name.replace('/', '_') + ".raw"), d);
            }
            StringBuilder teams = new StringBuilder();
            map.teams.each(t -> teams.append(t).append(','));
            System.out.println(name + " " + map.width + "x" + map.height + " version=" + map.version + " tags=" + map.tags.size + " spawns=" + map.spawns + " teams=" + teams + " preview=" + prev.width + "x" + prev.height + " crc=" + crc(prev));
        }
    }
}

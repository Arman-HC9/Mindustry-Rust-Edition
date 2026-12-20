import arc.files.*;
import arc.graphics.*;
import arc.packer.*;
import arc.util.*;

import java.util.concurrent.*;

/** The tail of tools/build.gradle `pack`: moves ui/icons, antialiases every sprite but the UI ones, packs the 4096 atlas. */
public class SpriteFinish{
    public static void main(String[] args) throws Exception{
        Fi out = new Fi(args[0]);
        Fi icons = out.child("ui/icons");
        if(icons.exists()){
            for(Fi f : icons.list()){
                f.copyTo(out.child("ui"));
            }
            icons.deleteDirectory();
        }

        ExecutorService executor = Executors.newFixedThreadPool(OS.cores);
        long ms = System.currentTimeMillis();
        out.walk(file -> {
            String s = file.path().replace("\\", "/");
            if(!file.extEquals("png")) return;
            if((s.contains("/ui/") && file.name().startsWith("icon-")) || s.contains(".9.png") || s.contains("aaaa")) return;
            executor.submit(() -> {
                Pixmap result = new Pixmap(file);
                Pixmaps.antialias(result);
                file.writePng(result);
                result.dispose();
            });
        });
        Threads.await(executor);
        System.out.println("Time taken for AA: " + (System.currentTimeMillis() - ms) / 1000f + " seconds");

        TexturePacker.process(out.absolutePath(), args[1], "sprites.aatls");
    }
}

import arc.*;
import arc.backend.sdl.*;
import arc.files.*;
import arc.func.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.TextureAtlas.*;
import arc.input.*;
import arc.math.*;
import arc.math.geom.*;
import arc.scene.*;
import arc.scene.event.*;
import arc.scene.style.*;
import arc.scene.ui.*;
import arc.scene.ui.layout.*;
import arc.struct.*;
import arc.util.*;
import arc.util.Log.*;
import arc.util.serialization.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.desktop.*;
import mindustry.entities.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.input.*;
import mindustry.io.*;
import mindustry.maps.Map;
import mindustry.type.*;
import mindustry.ui.*;
import mindustry.ui.FileChooser.*;
import mindustry.ui.dialogs.*;
import mindustry.world.*;
import mindustry.world.blocks.storage.CoreBlock.*;

import java.io.*;
import java.lang.reflect.*;
import java.nio.charset.*;
import java.util.*;

import static mindustry.Vars.*;

/**
 * Drives the original game through a list of screens and writes the element tree of each one, to compare it with the port: see tools/ui-compare.sh.
 * `java UiTour <steps file> <output folder> <width> <height>`; the steps and the output format are described in mindustry/core/src/ui_tour.rs.
 */
public class UiTour{
    static Fi out;
    static String stepsFile;
    static Seq<String> steps = new Seq<>();
    static Writer dump;
    static Seq<String> events = new Seq<>();
    static String clipboard, chosen;
    static boolean finished;

    static int stepIndex = -1, actionIndex, wait = 30;
    static String stepName;
    static String[] actions;
    static boolean explore;
    /** the permanent children of the scene root */
    static Seq<Element> base;

    public static void main(String[] args) throws Exception{
        if(System.getenv("TOUR_DEBUG") != null) Log.level = Log.LogLevel.debug;
        stepsFile = args[0];
        out = new Fi(args[1]);
        out.mkdirs();
        for(String line : new Fi(args[0]).readString().split("\n")){
            line = line.trim();
            if(!line.isEmpty() && !line.startsWith("#")) steps.add(line);
        }
        dump = new BufferedWriter(new OutputStreamWriter(out.child("dump.txt").write(false), StandardCharsets.UTF_8));

        Version.init();
        Vars.testMobile = !Objects.requireNonNullElse(System.getenv("MOBILE"), "").isEmpty();
        Vars.loadLogger();
        LogHandler parent = Log.logger;
        Log.logger = (level, text) -> {
            parent.log(level, text);
            if(level == LogLevel.err || level == LogLevel.warn) synchronized(events){ events.add("log " + level.name() + " " + firstLine(Strings.stripColors(text))); }
        };

        new SdlApplication(new DesktopLauncher(new String[0]){
            @Override
            public void update(){
                // (what the events of the mouse have started: the formation of the commanded units is computed in a thread)
                if(Vars.clientLoaded && Vars.mainExecutor instanceof java.util.concurrent.ThreadPoolExecutor e)
                    for(int idle = 0, k = 0; idle < 3 && k < 4000; k++) if(e.getActiveCount() == 0 && e.getQueue().isEmpty()) idle++; else{ idle = 0; Threads.sleep(0, 100000); }
                super.update();
                if(Vars.clientLoaded) frame();
            }

            @Override
            public void showFileChooser(FileChooserParams params){
                event("file chooser " + (params.open ? "open " : "save ") + params.title + " " + Arrays.toString(params.extensions));
                if(chosen != null){
                    Fi file = new Fi(chosen);
                    chosen = null;
                    if(params.open) params.handleChooseResult(new Fi[]{file});
                    else params.handleChooseResult(file);
                }
            }
        }, new SdlConfig(){{
            title = "Mindustry";
            width = Integer.parseInt(args[2]);
            height = Integer.parseInt(args[3]);
            coreProfile = true;
            vSyncEnabled = false;
            glVersions = new int[][]{{4, 6}, {4, 5}, {4, 4}, {4, 1}, {3, 3}, {3, 2}, {3, 1}, {2, 1}, {2, 0}};
        }}){
            // every frame lasts 1/60 s for the game (called after the measure of the real duration, before anything uses it)
            @Override
            public void defaultUpdate(){
                try{
                    Field delta = SdlGraphics.class.getDeclaredField("deltaTime");
                    delta.setAccessible(true);
                    delta.setFloat(Core.graphics, 1f / 60f);
                }catch(Exception e){
                    throw new RuntimeException(e);
                }
                super.defaultUpdate();
            }

            @Override
            public boolean openURI(String url){
                event("open " + url);
                return true;
            }

            @Override
            public boolean openFolder(String file){
                event("open folder");
                return true;
            }

            @Override
            public String getClipboardText(){
                return clipboard;
            }

            @Override
            public void setClipboardText(String text){
                clipboard = text;
                event("copy " + text.length());
            }

            @Override
            public void exit(){
                if(finished) super.exit();
                else event("exit");
            }
        };
        System.exit(0);
    }

    static void event(String text){
        synchronized(events){ events.add(text); }
    }

    static String firstLine(String s){
        int i = s.indexOf('\n');
        return i == -1 ? s : s.substring(0, i);
    }

    // ---- the steps

    static boolean idle(Object pathfinder, String fields){
        Thread thread = (Thread)get(pathfinder, "thread");
        if(thread == null) return true;
        if(thread.getState() != Thread.State.TIMED_WAITING || ((Seq<?>)get(get(pathfinder, "queue"), "runnables")).size > 0) return false;
        Object all = get(pathfinder, fields);
        for(Object field : all instanceof LongMap<?> m ? m.values() : (Seq<?>)all){
            if(((IntQueue)get(field, "frontier")).size > 0) return false;
        }
        return true;
    }

    static int turns;
    static final Set<Integer> doneTurns = Collections.synchronizedSet(new HashSet<>());
    static long frames, waitJoin;
    static String waitSignal;
    /** `Time.fixedMillis` of the patched `Time` class: `Time.millis()` follows the frames instead of the real time, like in the port. */
    static Field clockField;

    static{
        try{
            clockField = Time.class.getField("fixedMillis");
        }catch(NoSuchFieldException e){
            System.err.println("UiTour: the real clock is used (Time is not patched)");
        }
    }

    /** The hash sets of buildings depend on `System.identityHashCode`: their order changes from one computer to another. The comparison needs a stable one. */
    static void order(Class<?> type, String field){
        try{
            Field unsafe = sun.misc.Unsafe.class.getDeclaredField("theUnsafe");
            unsafe.setAccessible(true);
            sun.misc.Unsafe u = (sun.misc.Unsafe)unsafe.get(null);
            Field f = type.getDeclaredField(field);
            u.putObject(u.staticFieldBase(f), u.staticFieldOffset(f), new OrderedSet<>());
        }catch(Exception e){
            throw new RuntimeException(e);
        }
    }

    /** The original scales the positions of the sectors in place to draw the planets, then back: they change a little each time. The tour gives them back their values. */
    static final IdentityHashMap<arc.math.geom.Vec3, arc.math.geom.Vec3> sectorPositions = new IdentityHashMap<>();

    static void frame(){
        if(base == null) for(Planet p : content.planets()) for(Sector s : p.sectors){
            sectorPositions.putIfAbsent(s.tile.v, s.tile.v.cpy());
            for(var c : s.tile.corners) sectorPositions.putIfAbsent(c.v, c.v.cpy());
        }
        sectorPositions.forEach(arc.math.geom.Vec3::set);
        if(base == null){
            base = Core.scene.root.getChildren().copy();
            // (the background of the menu is made at random)
            Mathf.rand.setSeed(7);
            Reflect.set(ui.menufrag, "renderer", new mindustry.graphics.MenuRenderer());
            // (the order of the nodes of the research tree too)
            mindustry.content.TechTree.TechNode node = ui.research.lastNode;
            ui.research.nodes = new OrderedSet<>();
            ui.research.lastNode = null;
            ui.research.rebuildTree(node);
            // (and of the loadouts)
            Reflect.set(schematics, "loadouts", new OrderedMap<>());
            schematics.load();
            order(Building.class, "tmpTiles");
            order(Tile.class, "tileSet");
            order(mindustry.world.blocks.power.PowerNode.class, "graphs");
        }
        frames++;
        if(clockField != null){
            try{
                clockField.setLong(null, 1700000000000L + frames * 1000 / 60);
                arc.util.Timer.class.getMethod("step").invoke(null);
            }catch(ReflectiveOperationException e){
                throw new RuntimeException(e);
            }
        }
        if(slow > 0 && (state.isGame() || net.active())){
            Threads.sleep(slow);
            // the pathfinding threads finish their work, whatever the speed of the computer
            // (at least one turn of each thread for each frame, even when the computer is busy)
            int turn = ++turns;
            for(Object p : new Object[]{controlPath, pathfinder}) if(state.isPlaying() && get(p, "thread") != null) ((TaskQueue)get(p, "queue")).post(() -> doneTurns.add(turn));
            for(int k = 0; k < 2000 && state.isPlaying() && !(idle(controlPath, "fields") && idle(pathfinder, "threadList")); k++) Threads.sleep(2);
        }
        if(eachFrame) event("frame tick=" + num((float)state.tick) + " time=" + num3(Time.time) + " bullets=" + Groups.bullet.size() + " shooting=" + player.shooting + " camera=" + num(Core.camera.position.x) + "," + num(Core.camera.position.y) + "," + num(Core.camera.width) + " id=" + Reflect.<Integer>get(EntityGroup.class, "lastId") + " rand=" + Long.toHexString(Mathf.rand.getState(0)));
        for(String a : frameActions){
            int before = wait;
            try{
                run(a);
            }catch(Throwable e){
                throw new RuntimeException(e);
            }
            wait = before;
        }
        // (the preview of the generation dialog is made by a thread)
        if(top() instanceof mindustry.editor.MapGenerateDialog d && (boolean)get(d, "generating")){
            Threads.sleep(2);
            return;
        }
        if(finished || --wait >= 0) return;
        if(waitJoin > 0){
            boolean late = System.currentTimeMillis() > waitJoin;
            if(!late && !(net.client() && state.isPlaying())) return;
            if(late) event("join failed");
            waitJoin = 0;
        }
        if(waitSignal != null){
            if(!out.sibling("signal-" + waitSignal).exists()) return;
            waitSignal = null;
        }
        if(waitTick >= 0){
            if(!state.isGame() || state.tick < waitTick) return;
            waitTick = -1;
        }
        try{
            if(actions == null){
                if(++stepIndex >= steps.size){
                    dump.close();
                    finished = true;
                    Core.app.exit();
                    return;
                }
                String line = steps.get(stepIndex);
                int i = line.indexOf('=');
                stepName = line.substring(0, i).trim();
                explore = stepName.startsWith("*");
                actions = line.substring(i + 1).trim().split("\\s*;\\s*");
                actionIndex = 0;
                if(!stepName.startsWith("+")){
                    clean();
                    wait = 3;
                    synchronized(events){ events.clear(); }
                    return;
                }
                closePopups();
                synchronized(events){ events.clear(); }
            }
            if(actionIndex < actions.length){
                String a = actions[actionIndex++];
                wait = actionIndex == actions.length ? 10 : 2;
                try{
                    run(a);
                }catch(Throwable t){
                    Throwable c = Strings.getFinalCause(t);
                    event("exception " + c.getClass().getSimpleName() + ": " + c.getMessage());
                    c.printStackTrace();
                }
                return;
            }
            if(explore){
                // the same screen again for each clickable element of its top dialog
                // (`*name:from-to`: only some of them)
                int n = clickable().size, from = 0;
                Seq<String> more = new Seq<>();
                String base = stepName.substring(1);
                if(base.contains(":")){
                    String[] range = base.substring(base.indexOf(':') + 1).split("-");
                    base = base.substring(0, base.indexOf(':'));
                    from = Integer.parseInt(range[0]);
                    n = Math.min(n, Integer.parseInt(range[1]) + 1);
                }
                for(int i = from; i < n; i++) more.add(base + "/" + i + " = " + String.join("; ", actions) + "; nth:" + i);
                steps.remove(stepIndex);
                for(int i = 0; i < more.size; i++) steps.insert(stepIndex + i, more.get(i));
                stepIndex--;
                actions = null;
                wait = 0;
                return;
            }
            write(stepName);
            actions = null;
            wait = 0;
        }catch(IOException e){
            throw new RuntimeException(e);
        }
    }

    static void clean(){
        closePopups();
        if(!state.isMenu()) logic.reset();
        ui.loadfrag.hide();
        ui.hudfrag.shown = true;
        view = null;
        if(control.input != null) control.input.block = null;
        Core.scene.unfocusAll();
        clipboard = null;
        Mathf.rand.setSeed(7);
        Reflect.set(EntityGroup.class, "lastId", 0);
        // (the animations of the screens)
        Time.setInternalTime(1000);
        Time.globalTime = 1000;
        Reflect.set(Time.class, "globalTimeRaw", 1000.0);
    }

    static void closePopups(){
        // (no tooltip: the mouse is outside of the window)
        Core.scene.mouseMoved(-100, -100);
        for(int i = 0; i < 30; i++){
            Dialog d = null;
            for(Element e : Core.scene.root.getChildren()) if(e instanceof Dialog o) d = o;
            if(d == null) break;
            d.hide(null);
            if(d.getScene() != null) d.remove();
        }
        for(Element e : Core.scene.root.getChildren().copy()) if(!base.contains(e, true)) e.remove();
    }

    static void run(String a) throws Throwable{
        int i = a.indexOf(':');
        String cmd = i == -1 ? a : a.substring(0, i), arg = i == -1 ? "" : a.substring(i + 1);
        switch(cmd){
            case "" -> {}
            case "wait" -> wait = Integer.parseInt(arg);
            case "show" -> {
                Object d = UI.class.getField(arg).get(ui);
                d.getClass().getMethod("show").invoke(d);
            }
            case "click" -> {
                Element e = find(arg);
                if(e == null) throw new RuntimeException("no element " + arg);
                while(e != null && !clicks(e)) e = e.parent;
                if(e == null) throw new RuntimeException("not clickable " + arg);
                event("clicked " + describe(e));
                e.fireClick();
            }
            case "nth" -> {
                Seq<Element> all = clickable();
                if(Integer.parseInt(arg) >= all.size){
                    event("nothing to click " + arg);
                    return;
                }
                Element e = all.get(Integer.parseInt(arg));
                event("clicked " + describe(e));
                e.fireClick();
            }
            case "type" -> {
                String[] p = arg.split("=", 2);
                Seq<TextField> fields = new Seq<>();
                each(top(), e -> { if(e instanceof TextField f) fields.add(f); });
                TextField field = fields.get(Integer.parseInt(p[0]));
                if(!field.getText().isEmpty()) field.selectAll();
                field.paste(p[1], true);
            }
            case "choose" -> chosen = arg;
            case "clip" -> clipboard = arg.replace("\\n", "\n");
            case "tick" -> {
                waitTick = arg.startsWith("+") ? (int)state.tick + Integer.parseInt(arg.substring(1)) : Integer.parseInt(arg);
                wait = 0;
            }
            case "seed" -> {
                // (and the clock, which moves the flying units)
                Mathf.rand.setSeed(Integer.parseInt(arg));
                Time.setInternalTime(1000);
                wait = 0;
            }
            case "random" -> {
                boolean on = arg.equals("true");
                Rand r = on ? new Rand(){
                    @Override
                    public long nextLong(){
                        if(recording) event("random " + StackWalker.getInstance().walk(s -> s.filter(f -> !f.getClassName().startsWith("arc.math.") && !f.getClassName().startsWith("UiTour$")).limit(3)
                            .map(f -> f.getMethodName() + " " + f.getFileName() + ":" + f.getLineNumber()).collect(java.util.stream.Collectors.joining(" < "))));
                        return super.nextLong();
                    }
                } : new Rand();
                recording = false;
                r.setState(Mathf.rand.getState(0), Mathf.rand.getState(1));
                Mathf.rand = r;
                recording = on;
                wait = 0;
            }
            case "slow" -> {
                slow = Integer.parseInt(arg);
                wait = 0;
            }
            case "view" -> {
                // (`core`: from the first core of the team of the player)
                boolean relative = arg.startsWith("core,");
                String[] p = arg.replace("core,", "").split(",");
                if(view == null) Events.run(EventType.Trigger.preDraw, () -> { if(view != null) Core.camera.position.set(view[0], view[1]); });
                CoreBuild core = relative ? state.rules.defaultTeam.core() : null;
                view = new float[]{Float.parseFloat(p[0]) * tilesize + (core == null ? 0 : core.x), Float.parseFloat(p[1]) * tilesize + (core == null ? 0 : core.y)};
                Reflect.set(mindustry.core.Renderer.class, renderer, "camerascale", Float.parseFloat(p[2]));
                renderer.setScale(Float.parseFloat(p[2]));
                ui.hudfrag.shown = false;
                wait = 1;
            }
            case "empty", "benches", "turrets", "fights", "effects" -> {
                // the test bench (see Bench)
                String[] p = arg.split(",");
                int from = Integer.parseInt(p[0]), count = Integer.parseInt(p[1]);
                switch(cmd){
                    case "empty" -> Bench.empty(from, count);
                    case "benches" -> Bench.benches(from, count);
                    case "turrets" -> Bench.turrets(from, count);
                    case "effects" -> Bench.effects(from, count);
                    default -> Bench.fights(from, count);
                }
                wait = 0;
            }
            case "gen" -> {
                String[] p = arg.split(",");
                Planet planet = content.planets().find(x -> x.name.equals(p[0]));
                for(int k = Integer.parseInt(p[1]); k < planet.sectors.size; k += Integer.parseInt(p[2])) event(Bench.generate(planet.sectors.get(k), p.length > 3 ? p[3] : ""));
                logic.reset();
                wait = 0;
            }
            case "rules" -> {
                // the rules and the markers, a value per word
                event2("rules" + flat(JsonIO.write(state.rules)));
                IntMap<mindustry.game.MapObjectives.ObjectiveMarker> markers = Reflect.get(state.markers, "map");
                for(var e : markers.entries()) event2("marker" + e.key + flat(JsonIO.write(e.value)));
                wait = 0;
            }
            // the parts of the screen that are not dialogs
            case "fragment" -> {
                switch(arg){
                    case "console" -> {
                        ui.consolefrag.toggleMobile();
                        ui.consolefrag.toggle();
                    }
                    case "chat" -> ui.chatfrag.toggle();
                    case "players" -> ui.listfrag.toggle();
                    case "minimap" -> ui.minimapfrag.toggle();
                }
            }
            case "name" -> {
                player.name = arg;
                Core.settings.put("name", arg);
                wait = 0;
            }
            case "host" -> {
                // host:<port>: opens the game to the network
                try{
                    net.host(Integer.parseInt(arg));
                }catch(IOException e){
                    throw new RuntimeException(e);
                }
                player.admin = true;
                wait = 0;
            }
            case "join" -> {
                // join:<ip>:<port>: connects, and waits for the world
                int port = arg.lastIndexOf(':');
                ui.join.connect(arg.substring(0, port), Integer.parseInt(arg.substring(port + 1)));
                waitJoin = System.currentTimeMillis() + 20000;
            }
            case "chat" -> {
                Call.sendChatMessage(arg);
                wait = 0;
            }
            // to keep two games together: a file next to the output folders
            case "signal" -> {
                out.sibling("signal-" + arg).writeString("1");
                wait = 0;
            }
            case "await" -> {
                waitSignal = arg;
                wait = 0;
            }
            case "do" -> {
                Bench.line(arg, null);
                // (the formation of a group is computed in another thread: the port has it at once)
                if(arg.startsWith("command") || arg.startsWith("attack")) Threads.sleep(30);
                wait = 0;
            }
            case "scene" -> {
                Bench.scene(new Fi(stepsFile).sibling("scenes").child(arg + ".txt"));
                wait = 0;
            }
            case "paths" -> {
                paths();
                wait = 0;
            }
            case "weather" -> {
                // the weather and what it changes, to the last bit
                for(WeatherState w : Groups.weather) event("weather " + w.weather.name + " opacity=" + hexf(w.opacity) + " intensity=" + hexf(w.intensity) + " life=" + hexf(w.life) + " effect=" + hexf(w.effectTimer) + " wind=" + hexf(w.windVector.x) + "," + hexf(w.windVector.y));
                event("env light=" + hexf(state.envAttrs.get(mindustry.world.meta.Attribute.light)) + " solar=" + hexf(state.rules.solarMultiplier) + " ambient=" + hexf(state.rules.ambientLight.a) + " lighting=" + state.rules.lighting + " delta=" + hexf(Time.delta) + " time=" + hexf(Time.time));
                if(state.getSector() != null){
                    Sector s = state.getSector();
                    event("universe seconds=" + hexf(universe.secondsf()) + " rotation=" + hexf(s.planet.getRotation()) + " light=" + hexf(s.getLight()) + " position=" + hexf(s.planet.position.x) + "," + hexf(s.planet.position.y) + "," + hexf(s.planet.position.z));
                }
                wait = 0;
            }
            case "ai" -> {
                // the units in the order of their updates, with what their AI does
                int k = 0;
                for(Unit u : Groups.unit){
                    StringBuilder s = new StringBuilder(String.format(Locale.ROOT, "ai %d id=%d %s %d %.5f,%.5f rot=%.5f vel=%.5f,%.5f", k++, u.id, u.type.name, u.team.id, u.x, u.y, u.rotation, u.vel.x, u.vel.y));
                    if(u.controller() instanceof mindustry.ai.types.CommandAI c){
                        s.append(" command=").append(c.command == null ? "null" : c.command.name).append(" pos=").append(c.targetPos == null ? "null" : String.format(Locale.ROOT, "%.5f,%.5f", c.targetPos.x, c.targetPos.y))
                        .append(" queue=").append(c.commandQueue.size).append(" attack=").append(target(c.attackTarget)).append(" target=").append(target(get(c, "target"))).append(" group=").append(c.group == null ? "-1" : c.groupIndex + String.format(Locale.ROOT, ":%.5f,%.5f:%s", c.group.positions[c.groupIndex * 2], c.group.positions[c.groupIndex * 2 + 1], c.group.valid));
                        Object sub = get(c, "commandController");
                        if(sub != null) s.append(" sub=").append(target(get(sub, "target")));
                        if(sub instanceof mindustry.ai.types.BuilderAI b) s.append(" assist=").append(target(b.assistFollowing)).append(" following=").append(target(b.following)).append(" enemy=").append(target(b.enemy));
                        if(sub instanceof mindustry.ai.types.RepairAI b) s.append(" avoid=").append(target(get(b, "avoid"))).append(" damaged=").append(target(get(b, "damagedTarget")));
                    }
                    event(s.toString());
                }
                wait = 0;
            }
            case "order" -> {
                // the buildings in the order of their updates, with their neighbours
                int k = 0;
                for(Building b : Groups.build){
                    StringBuilder s = new StringBuilder("order " + (k++) + " " + target(b) + " cdump=" + b.cdump + " near=");
                    for(Building o : b.proximity) s.append(o.tile.x).append(',').append(o.tile.y).append(' ');
                    event(s.toString());
                }
                wait = 0;
            }
            case "graph" -> {
                // the power graph of the building at x,y
                String[] p = arg.split(",");
                mindustry.world.blocks.power.PowerGraph g = world.build(Integer.parseInt(p[0]), Integer.parseInt(p[1])).power.graph;
                event(String.format(Locale.ROOT, "graph all=%d needed=%.5f produced=%.5f stored=%.5f", g.all.size, g.getPowerNeeded(), g.getPowerProduced(), g.getBatteryStored()));
                for(Building b : g.producers) event(String.format(Locale.ROOT, "graph + %s %.5f enabled=%s eff=%.5f", target(b), b.getPowerProduction() * b.delta(), b.enabled, b.efficiency));
                for(Building b : g.consumers) event(String.format(Locale.ROOT, "graph - %s %.5f consumes=%s delta=%.5f", target(b), b.block.consPower.requestedPower(b), b.shouldConsumePower, b.delta()));
                for(Building b : g.batteries) event(String.format(Locale.ROOT, "graph = %s %.5f", target(b), b.power.status));
                wait = 0;
            }
            case "physics" -> {
                Object[] worlds = (Object[])get(Vars.unitPhysics, "physics");
                for(int k = 0; k < worlds.length; k++){
                    for(Object b : (Seq<?>)get(worlds[k], "bodies")) event("layer " + k + " " + String.format(Locale.ROOT, "%.5f,%.5f radius=%.5f mass=%.5f local=%s", get(b, "x"), get(b, "y"), get(b, "radius"), get(b, "mass"), get(b, "local")));
                }
                wait = 0;
            }
            case "clock" -> clock = true;
            case "logic" -> {
                // the logic dialog with the program of a file of `scenes`, or an empty one: `logic:<name>[,world]`
                String[] p = arg.split(",");
                Fi file = new Fi(stepsFile).sibling("scenes").child(p[0] + ".txt");
                ui.logic.show(file.exists() ? file.readString() : "", null, p.length > 1, text -> event("program " + text.length() + " " + text.hashCode()));
            }
            case "top" -> {
                topOnly = arg.equals("true");
                wait = 0;
            }
            case "bytes" -> {
                writeBytes = arg.equals("true");
                wait = 0;
            }
            case "controls" -> {
                event(controls());
                wait = 0;
            }
            case "frames" -> {
                eachFrame = !arg.equals("false");
                frameActions = Seq.with(arg.split("\\+")).removeAll(x -> x.equals("true") || x.equals("false"));
                wait = 0;
            }
            case "items" -> {
                StringBuilder s = new StringBuilder("items ");
                for(Unit u : Groups.unit) if(u.stack.amount > 0 || u.itemTime() > 0.001f) s.append(u.id).append(':').append(u.stack.amount).append(':').append(num3(u.itemTime())).append('|');
                event(s.toString());
                wait = 0;
            }
            case "world" -> {
                writeWorld = true;
                digits = arg.isEmpty() ? 1 : Integer.parseInt(arg);
                wait = 0;
            }
            case "set" -> {
                String[] p = arg.split("=", 2);
                Core.settings.put(p[0], p[1].equals("true") ? Boolean.TRUE : p[1].equals("false") ? Boolean.FALSE : Strings.canParseInt(p[1]) ? (Object)Integer.parseInt(p[1]) : p[1]);
            }
            case "unlock" -> {
                for(ContentType t : ContentType.all) for(Content c : content.getBy(t)) if(c instanceof UnlockableContent u && (arg.equals("all") || u.name.equals(arg))) u.quietUnlock();
            }
            case "content" -> {
                String[] p = arg.split("/");
                ui.content.show(content.getByName(ContentType.valueOf(p[0]), p[1]));
            }
            case "planet" -> {
                // the planet map with a selected sector: `planet:<planet>-<id>`
                String[] p = arg.split("-");
                Planet planet = content.planets().find(x -> x.name.equals(p[0]));
                ui.planet.show();
                ui.planet.viewPlanet(planet, false);
                ui.planet.lookAt(planet.sectors.get(Integer.parseInt(p[1])));
                ui.planet.selectSector(planet.sectors.get(Integer.parseInt(p[1])));
            }
            case "sectors" -> {
                // one step for each sector of the planet that has a base, a save or a preset
                Seq<String> more = new Seq<>();
                for(Sector s : content.planets().find(x -> x.name.equals(arg)).sectors) if(s.hasBase() || s.hasSave() || s.preset != null) more.add("sector/" + arg + "/" + s.id + " = planet:" + arg + "-" + s.id + "; wait:40");
                for(int k = 0; k < more.size; k++) steps.insert(stepIndex + 1 + k, more.get(k));
            }
            case "contents" -> {
                // one step for each content of the type
                Seq<String> more = new Seq<>();
                for(Content c : content.getBy(ContentType.valueOf(arg))) if(c instanceof UnlockableContent u) more.add("content/" + arg + "/" + u.name + " = content:" + arg + "/" + u.name);
                for(int k = 0; k < more.size; k++) steps.insert(stepIndex + 1 + k, more.get(k));
            }
            case "play" -> {
                Map map = maps.all().find(m -> m.plainName().equals(arg));
                control.playMap(map, map.rules(), true);
            }
            case "save" -> {
                // a save file, like the load dialog does
                mindustry.io.SaveIO.load(new Fi(arg));
                Mathf.rand.setSeed(7);
                Time.setInternalTime(1000);
                state.set(GameState.State.playing);
                wait = 0;
            }
            case "wave" -> {
                for(int k = 0; k < Integer.parseInt(arg); k++) logic.runWave();
                wait = 0;
            }
            case "sector" -> {
                String[] p = arg.split("-");
                Planet planet = content.planets().find(x -> x.name.equals(p[0]));
                control.playSector(planet.sectors.get(Integer.parseInt(p[1])));
            }
            case "preset" -> {
                SectorPreset p = content.getByName(ContentType.sector, arg);
                universe.clearLoadoutInfo();
                control.playSector(p.sector);
            }
            case "skipland" -> {
                Reflect.set(renderer, "landTime", 0f);
                player.deathTimer = Player.deathDelay;
            }
            case "pause" -> state.set(GameState.State.paused);
            case "resume" -> state.set(GameState.State.playing);
            case "give" -> {
                for(Item item : content.items()) player.core().items.set(item, Integer.parseInt(arg));
            }
            case "build", "config" -> {
                // build:<block>,<dx>,<dy>: places a block next to the core; config:… opens its configuration
                String[] p = arg.split(",");
                Tile tile = world.tile(player.core().tileX() + Integer.parseInt(p[1]), player.core().tileY() + Integer.parseInt(p[2]));
                if(cmd.equals("build")) tile.setBlock(content.block(p[0]), player.team(), 0);
                else control.input.config.showConfig(tile.build);
            }
            case "display" -> {
                // the panel shown when a building is hovered
                String[] p = arg.split(",");
                Table table = new Table();
                table.setFillParent(true);
                world.tile(player.core().tileX() + Integer.parseInt(p[0]), player.core().tileY() + Integer.parseInt(p[1])).build.display(table);
                Core.scene.add(table);
            }
            case "displays" -> {
                // one step for each block with a building: placed next to the core, with its panel
                Seq<String> more = new Seq<>();
                for(Block b : content.blocks()) if(b.hasBuilding() && !b.isStatic()) more.add("+display/" + b.name + " = build:" + b.name + "," + arg + "; display:" + arg);
                for(int k = 0; k < more.size; k++) steps.insert(stepIndex + 1 + k, more.get(k));
            }
            case "configs" -> {
                // one step for each configurable block: its configuration panel
                Seq<String> more = new Seq<>();
                for(Block b : content.blocks()) if(b.hasBuilding() && b.configurable) more.add("+config/" + b.name + " = build:" + b.name + "," + arg + "; config:" + b.name + "," + arg);
                for(int k = 0; k < more.size; k++) steps.insert(stepIndex + 1 + k, more.get(k));
            }
            case "unit" -> {
                // a unit of the player's team next to the core, with its panel
                // (alone: units at the same place are pushed at random)
                for(Unit u : Groups.unit.copy(new Seq<>())) if(!u.isPlayer()) u.remove();
                UnitType type = content.unit(arg);
                Unit unit = type.spawn(player.team(), player.core().x + 80f, player.core().y);
                Table table = new Table();
                table.setFillParent(true);
                unit.display(table);
                Core.scene.add(table);
            }
            case "spawn" -> {
                // spawn:<unit>,<dx>,<dy>[,<team>]: a unit at that distance of the core (world units)
                String[] p = arg.split(",");
                content.unit(p[0]).spawn(p.length > 3 ? Team.get(Integer.parseInt(p[3])) : player.team(), player.core().x + Float.parseFloat(p[1]), player.core().y + Float.parseFloat(p[2]));
                wait = 0;
            }
            case "units" -> {
                Seq<String> more = new Seq<>();
                for(UnitType u : content.units()) if(!u.internal) more.add("+unit/" + u.name + " = unit:" + u.name);
                for(int k = 0; k < more.size; k++) steps.insert(stepIndex + 1 + k, more.get(k));
            }
            case "select" -> control.input.block = arg.isEmpty() ? null : content.block(arg);
            case "key" -> Core.scene.keyDown(KeyCode.valueOf(arg));
            case "mouse" -> {
                String[] p = arg.split(",");
                Core.scene.mouseMoved(Integer.parseInt(p[0]), Integer.parseInt(p[1]));
            }
            case "menu" -> {
                // the background of the main menu made with that seed
                Mathf.rand.setSeed(Integer.parseInt(arg));
                Reflect.set(ui.menufrag, "renderer", new mindustry.graphics.MenuRenderer());
                wait = 1;
            }
            case "input" -> {
                input(arg);
                wait = 0;
            }
            default -> throw new RuntimeException("unknown action " + a);
        }
    }

    static String config(Object o){
        if(o == null) return "null";
        if(o instanceof mindustry.ctype.MappableContent c) return c.name;
        if(o instanceof Point2 p) return p.x + ":" + p.y;
        if(o instanceof Point2[] a) return Seq.with(a).toString("/", UiTour::config);
        if(o instanceof byte[] b) return "bytes" + b.length + ":" + Arrays.hashCode(b);
        if(o instanceof Building b) return b.tile.x + ":" + b.tile.y;
        return o.toString().replace(' ', '_').replace('\n', '/');
    }

    static String plans(Iterable<BuildPlan> plans){
        StringBuilder s = new StringBuilder("[");
        for(BuildPlan p : plans) s.append(p.x).append(',').append(p.y).append(',').append(p.rotation).append(',').append(p.block == null ? "null" : p.block.name).append(p.breaking ? ",break" : "").append(',').append(config(p.config)).append(',').append(num3(p.animScale)).append('|');
        return s.append(']').toString();
    }


    /** What the player does with the mouse, the keyboard or the fingers. */
    static String controls(){
        InputHandler in = control.input;
        Unit u = player.unit();
        String s = "control block=" + (in.block == null ? "null" : in.block.name) + " rot=" + in.rotation + " build=" + in.isBuilding + " auto=" + in.buildWasAutoPaused + " drop=" + in.droppingItem + " command=" + in.commandMode + " rect=" + (in.commandRect ? num(in.commandRectX) + "," + num(in.commandRectY) : "-")
            + " units=" + in.selectedUnits.toString(",", x -> x.id + "") + " buildings=" + in.commandBuildings.toString("|", x -> x.tile.x + "," + x.tile.y) + " shooting=" + player.shooting + " boosting=" + player.boosting + " typing=" + player.typing + " mouse=" + num3(player.mouseX) + "," + num3(player.mouseY)
            + " move=" + (u == null ? "-" : hexf(u.vel.x) + "," + hexf(u.vel.y) + "," + hexf(u.rotation)) + " aim=" + (u == null ? "-" : num3(u.aimX) + "," + num3(u.aimY) + " mine=" + (u.mineTile == null ? "-" : u.mineTile.x + "," + u.mineTile.y)) + " select=" + plans(in.selectPlans) + " line=" + plans(in.linePlans) + " queue=" + (u == null ? "-" : plans(u.plans))
            + " schem=" + (in.lastSchematic == null ? "-" : in.lastSchematic.width + "x" + in.lastSchematic.height + ":" + in.lastSchematic.tiles.size) + " config=" + (in.config.isShown() ? target(in.config.getSelected()) : "-") + " inv=" + target(get(in.inv, "build")) + " plan=" + (((Element)get(in.planConfig, "table")).visible) + " spectate=" + target(in.spectating)
            + " camera=" + num3(Core.camera.position.x) + "," + num3(Core.camera.position.y) + "," + num3(Core.camera.width) + " scale=" + num3((float)get(renderer, "targetscale"));
        if(in instanceof DesktopInput d){
            s += " mode=" + d.mode + " sel=" + d.selectX + "," + d.selectY + " schematic=" + d.schemX + "," + d.schemY + "," + d.schematicX + "," + d.schematicY + " last=" + d.lastLineX + "," + d.lastLineY + " splan=" + (d.splan == null ? "-" : d.splan.x + "," + d.splan.y)
                + " deleting=" + d.deleting + " shoot=" + d.shouldShoot + " panning=" + d.panning + " moved=" + d.movedPlan + " group=" + d.lastCtrlGroup;
        }else if(in instanceof MobileInput m){
            s += " mode=" + m.mode + " line=" + m.lineStartX + "," + m.lineStartY + "," + m.lastLineX + "," + m.lastLineY + "," + num3(m.lineScale) + " selecting=" + m.selecting + " lines=" + m.lineMode + " schematics=" + m.schematicMode + " rebuild=" + m.rebuildMode + " next=" + m.queueCommandMode + " down=" + m.down
                + " manual=" + m.manualShooting + " shift=" + num3(m.shiftDeltaX) + "," + num3(m.shiftDeltaY) + " target=" + target(m.target) + " payload=" + target(m.payloadTarget) + " tapped=" + target(m.unitTapped) + "," + target(m.buildingTapped) + " removals=" + plans(m.removals) + " placed=" + (m.lastPlaced == null ? "-" : m.lastPlaced.x + "," + m.lastPlaced.y);
        }
        return s;
    }

    static void paths(){
        // the pathfinding of the commanded units: the fields (with the sum of the weights of each cluster) and the requests
        Seq<String> lines = new Seq<>();
        for(Object field : ((LongMap<?>)get(controlPath, "fields")).values()){
            StringBuilder s = new StringBuilder("path field " + get(field, "mapKey") + " goal=" + get(field, "goalPos") + " frontier=" + ((IntQueue)get(field, "frontier")).size + " clusters=");
            Seq<String> clusters = new Seq<>();
            for(IntMap.Entry<?> e : ((IntMap<?>)get(field, "fields")).entries()){
                long h = 0;
                for(int w : (int[])e.value) h = h * 31 + w;
                clusters.add(e.key + ":" + Long.toHexString(h & 0xffffffffL));
            }
            lines.add(s + clusters.sort().toString("|"));
        }
        for(Object r : ((ObjectMap<?, ?>)get(controlPath, "unitRequests")).values()){
            Unit u = (Unit)get(r, "unit");
            Tile target = (Tile)get(r, "lastTargetTile");
            Object old = get(r, "oldCache");
            lines.add("path request " + u.type.name + " " + u.id + " to=" + get(r, "destination") + " path=" + ((IntSeq)get(r, "resultPath")).toString(",") + " tile=" + get(r, "lastTile") + " target=" + (target == null ? "null" : target.x + "," + target.y) + " old=" + (old == null ? "null" : get(old, "mapKey")) + " notFound=" + get(r, "notFound") + " invalid=" + get(r, "invalidated") + " ray=" + get(r, "lastRaycastResult"));
        }
        for(String l : lines.sort()) event(l);
    }

    /** An event of the mouse or of the keyboard, as SDL sends it (y from the top of the window in SDL, from the bottom here). */
    static void input(String arg){
        String[] p = arg.split(",");
        int h = Core.graphics.getHeight(), x = Core.input.mouseX(), y = h - Core.input.mouseY();
        int[] event = new int[64];
        switch(p[0]){
            case "move" -> { event[0] = 2; event[1] = Integer.parseInt(p[1]); event[2] = h - Integer.parseInt(p[2]); }
            case "tile" -> {
                Vec2 v = Core.camera.project(new Vec2(Float.parseFloat(p[1]) * tilesize, Float.parseFloat(p[2]) * tilesize));
                event[0] = 2; event[1] = (int)v.x; event[2] = h - (int)v.y;
            }
            case "down", "up" -> { event[0] = 3; event[1] = p[0].equals("down") ? 1 : 0; event[2] = x; event[3] = y; event[4] = p[1].equals("right") ? 3 : p[1].equals("middle") ? 2 : 1; }
            case "scroll" -> { event[0] = 4; event[2] = Integer.parseInt(p[1]); }
            case "keydown", "keyup" -> {
                event[0] = 5;
                event[1] = p[0].equals("keydown") ? 1 : 0;
                KeyCode key = KeyCode.valueOf(p[1]);
                for(int i = 0; i < 512; i++) if(SdlScanmap.getCode(i) == key){ event[4] = i; break; }
            }
            default -> throw new RuntimeException("unknown input " + arg);
        }
        try{
            Method m = SdlInput.class.getDeclaredMethod("handleInput", int[].class);
            m.setAccessible(true);
            m.invoke(Core.input, (Object)event);
        }catch(ReflectiveOperationException e){
            throw new RuntimeException(e);
        }
    }

    /** The last visible thing added to the scene, or its root. */
    static Element top(){
        Element d = null;
        for(Element e : Core.scene.root.getChildren()) if(e.visible && !base.contains(e, true)) d = e;
        return d == null ? Core.scene.root : d;
    }

    static void each(Element e, arc.func.Cons<Element> cons){
        if(!e.visible) return;
        cons.get(e);
        if(e instanceof Group g) for(Element c : g.getChildren()) each(c, cons);
    }

    /** `#name`, `~drawable name` or the text of a label (a bundle key with `@`). */
    static Element find(String sel){
        String text = sel.startsWith("@") ? Core.bundle.get(sel.substring(1)) : sel;
        Element[] res = {null};
        each(top(), e -> {
            if(res[0] != null) return;
            if(sel.startsWith("#") ? sel.substring(1).equals(e.name) :
               sel.startsWith("~") ? e instanceof Image im && sel.substring(1).equals(drawable(im.getDrawable())) :
               e instanceof Label l && l.getText().toString().equals(text)) res[0] = e;
        });
        return res[0];
    }

    static boolean clicks(Element e){
        for(arc.scene.event.EventListener l : e.getListeners()) if(l instanceof ClickListener) return true;
        return false;
    }

    static Seq<Element> clickable(){
        Seq<Element> res = new Seq<>();
        each(top(), e -> {
            if(e.touchable == Touchable.enabled && !(e instanceof Button b && b.isDisabled()) && !(e instanceof TextField) && clicks(e)) res.add(e);
        });
        return res;
    }

    static String describe(Element e){
        String[] res = {""};
        each(e, c -> {
            if(res[0].isEmpty() && c instanceof Label l) res[0] = str(l.getText().toString());
            if(res[0].isEmpty() && c instanceof Image im) res[0] = drawable(im.getDrawable());
        });
        return className(e) + " " + res[0];
    }

    // ---- the element tree

    static void write(String name) throws IOException{
        dump.write("=== " + name + "\n");
        synchronized(events){
            for(String e : events) dump.write("! " + e.replace("\n", "\\n") + "\n");
            events.clear();
        }
        if(clock) dump.write("! clock frame=" + Core.graphics.getFrameId() + " time=" + num3(Time.time) + " global=" + num3(Time.globalTime) + " delta=" + num3(Time.delta) + "\n");
        if(state.isGame()) dump.write("! game " + game() + "\n");
        for(String l : extra) dump.write("# " + l + "\n");
        extra.clear();
        if(writeWorld){
            writeWorld = false;
            writeWorld();
        }
        Seq<Element> popups = Core.scene.root.getChildren().copy().select(e -> e.visible && !base.contains(e, true));
        if(topOnly && popups.size > 1) popups.removeRange(0, popups.size - 2);
        for(Element e : popups.isEmpty() ? Seq.with(Core.scene.root) : popups) element(e, 0, null, "");
        dump.flush();
        if(new Fi(out.path() + "/shots").exists()) ScreenUtils.saveScreenshot(out.child("shots").child(name.replace('/', '_') + ".png"));
    }

    // ---- the state of the game

    static boolean writeWorld, clock, recording, eachFrame;
    static Seq<String> frameActions = new Seq<>();
    /** the position of the camera, chosen by `view` */
    static float[] view;
    /** decimals of the positions, speeds and angles of `world` */
    static int digits = 1;
    /** the step goes on when the game reaches this tick */
    static int waitTick = -1;
    /** milliseconds between two frames of the game: the pathfinding of the original runs in a thread, 30 times per second */
    static int slow;

    /** the variables of a processor */
    static String logicVars(mindustry.world.blocks.logic.LogicBlock.LogicBuild l){
        StringBuilder s = new StringBuilder("vars=");
        for(mindustry.logic.LVar v : l.executor.vars){
            if(!v.constant) s.append(v.name).append(':').append(v.isobj ? mindustry.logic.LExecutor.PrintI.toString(v.objval).replace(' ', '_') : Double.toString(v.numval)).append('|');
        }
        return s.append(" text=").append(l.executor.textBuffer.toString().replace(' ', '_').replace('\n', '/')).append(" graphics=").append(l.executor.graphicsBuffer.size).toString();
    }

    static Seq<String> extra = new Seq<>();

    static void event2(String line){
        extra.add(line);
    }

    static String flat(String json){
        StringBuilder b = new StringBuilder();
        for(JsonValue v = new JsonReader().parse(json).child; v != null; v = v.next) b.append(' ').append(v.name).append('=').append(v.toJson(JsonWriter.OutputType.minimal).replace(' ', '_').replace('\n', '/'));
        return b.toString();
    }

    static String game(){
        Unit u = player.unit();
        CoreBuild core = player.core();
        StringBuilder items = new StringBuilder();
        if(core != null) core.items.each((item, amount) -> items.append(item.name).append(':').append(amount).append(','));
        return "tick=" + num((float)state.tick) + " wave=" + state.wave + " countdown=" + num(state.wavetime) + " enemies=" + state.enemies + " units=" + Groups.unit.size() + " builds=" + Groups.build.size() + " bullets=" + Groups.bullet.size()
        + " camera=" + num(Core.camera.position.x) + "," + num(Core.camera.position.y) + "," + num(Core.camera.width) + "," + num(Core.camera.height)
        + " player=" + (u == null || player.dead() ? "dead" : u.type.name + "," + num(u.x) + "," + num(u.y) + "," + num(u.rotation) + "," + num(u.health)) + " items=" + items + " id=" + Reflect.<Integer>get(EntityGroup.class, "lastId") + " rand=" + Long.toHexString(Mathf.rand.getState(0));
    }

    static String hexf(float f){
        return Integer.toHexString(Float.floatToIntBits(f));
    }

    /** Every unit and building, sorted by place. */
    static String prec(float f){
        return String.format(Locale.ROOT, "%." + digits + "f", f);
    }

    /** `top:true`: only the last dialog of the screen is written */
    static boolean topOnly;
    /** `bytes:true`: the buildings and the units are also written as in a save */
    static boolean writeBytes;

    static String hex(Cons<arc.util.io.Writes> cons){
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        cons.get(new arc.util.io.Writes(new DataOutputStream(out)));
        StringBuilder s = new StringBuilder();
        for(byte b : out.toByteArray()) s.append(Character.forDigit((b >> 4) & 15, 16)).append(Character.forDigit(b & 15, 16));
        return s.toString();
    }

    static void writeWorld() throws IOException{
        Seq<String> lines = new Seq<>();
        for(Unit u : Groups.unit) lines.add("U " + u.type.name + " " + u.team.id + " " + prec(u.x) + "," + prec(u.y) + " rot=" + prec(u.rotation) + " hp=" + num(u.health) + " shield=" + num(u.shield) + " item=" + u.stack.item.name + ":" + u.stack.amount + " vel=" + (digits > 3 ? prec(u.vel.x) + "," + prec(u.vel.y) : num3(u.vel.x) + "," + num3(u.vel.y)) + " plans=" + u.plans.size + " elev=" + num3(u.elevation) + " speed=" + num3(u.speed()) + " floor=" + num3(u.floorSpeedMultiplier()) + " drag=" + num3(u.drag) + (writeBytes ? " data=" + hex(u::write) : ""));
        for(Building b : Groups.build){
            StringBuilder s = new StringBuilder("B " + b.block.name + " " + b.tile.x + "," + b.tile.y + " " + b.team.id + " rot=" + b.rotation + " hp=" + num(b.health) + " eff=" + num3(b.efficiency) + " warmup=" + num3(b.warmup()) + " progress=" + num3(b.progress()) + (b instanceof mindustry.world.blocks.defense.turrets.BaseTurret.BaseTurretBuild t ? " aim=" + prec(t.rotation) : ""));
            if(b instanceof mindustry.world.blocks.logic.LogicBlock.LogicBuild l){
                s.append(' ').append(logicVars(l));
            }
            if(b instanceof mindustry.world.blocks.logic.MemoryBlock.MemoryBuild m){
                s.append(" memory=");
                Object[] objects = (Object[])get(m, "objectMemory");
                double[] numbers = (double[])get(m, "numberMemory");
                for(int k = 0; k < numbers.length; k++){
                    boolean number = objects[k] == get(m, "sentinel");
                    if(!number || numbers[k] != 0) s.append(k).append(':').append(number ? Double.toString(numbers[k]) : mindustry.logic.LExecutor.PrintI.toString(objects[k]).replace(' ', '_')).append('|');
                }
            }
            if(b instanceof mindustry.world.blocks.logic.MessageBlock.MessageBuild m) s.append(" message=").append(m.message.toString().replace(' ', '_').replace('\n', '/'));
            if(b.items != null && b.items.any()){
                s.append(" items=");
                b.items.each((item, amount) -> s.append(item.name).append(':').append(amount).append(','));
            }
            if(b.liquids != null && b.liquids.currentAmount() > 0) s.append(" liquid=").append(b.liquids.current().name).append(':').append(num3(b.liquids.currentAmount()));
            if(b.power != null) s.append(" power=").append(num3(b.power.status)).append(",links").append(b.power.links.size);
            if(writeBytes) s.append(" data=").append(hex(b::writeAll));
            lines.add(s.toString());
        }
        for(Bullet b : Groups.bullet) lines.add("b " + b.team.id + " " + prec(b.x) + "," + prec(b.y) + " damage=" + num(b.damage) + " time=" + num(b.time));
        lines.sort();
        for(String l : lines) dump.write("# " + l + "\n");
    }

    static StringBuilder line = new StringBuilder();

    static void element(Element e, int depth, Table table, String prefix) throws IOException{
        line.setLength(0);
        for(int i = 0; i < depth; i++) line.append(' ');
        line.append(prefix).append(className(e));
        line.append("\tpos=").append(num(e.x)).append(',').append(num(e.y)).append("\tsize=").append(num(e.getWidth())).append(',').append(num(e.getHeight()));
        if(e.name != null) kv("name", e.name);
        if(e.touchable != Touchable.enabled) kv("touch", e.touchable.name());
        if(e.color.rgba8888() != -1) kv("color", e.color.toString());
        if(e.scaleX != 1 || e.scaleY != 1) kv("scale", num(e.scaleX) + "," + num(e.scaleY));
        if(e.rotation != 0) kv("rotation", num(e.rotation));
        if(e.translation.x != 0 || e.translation.y != 0) kv("translation", num(e.translation.x) + "," + num(e.translation.y));
        if(e.fillParent) kv("fillParent", "");
        if(!e.cullable) kv("notCullable", "");
        if(e.visibility != null) kv("visibility", "");
        if(e.touchablility != null) kv("touchability", "");
        if(get(e, "update") != null) kv("update", "");
        int listeners = e.getListeners().size, captures = e.getCaptureListeners().size;
        if(listeners != 0) kv("listeners", listeners + "");
        if(captures != 0) kv("captures", captures + "");
        if(e.userObject != null) kv("userObject", "");

        if(e instanceof Label l){
            kv("text", str(l.getText().toString()));
            if(l.getLabelAlign() != Align.left || l.getLineAlign() != Align.left) kv("align", l.getLabelAlign() + "," + l.getLineAlign());
            if((boolean)get(l, "wrap")) kv("wrap", "");
            if(get(l, "ellipsis") != null) kv("ellipsis", (String)get(l, "ellipsis"));
            if(l.getFontScaleX() != 1 || l.getFontScaleY() != 1) kv("fontScale", num3(l.getFontScaleX()) + "," + num3(l.getFontScaleY()));
            kv("font", font(l.getStyle().font));
            if(l.getStyle().fontColor != null) kv("fontColor", l.getStyle().fontColor.toString());
            if(l.getStyle().background != null) kv("background", drawable(l.getStyle().background));
        }
        if(e instanceof Image im){
            kv("image", drawable(im.getDrawable()));
            kv("scaling", ((Scaling)get(im, Image.class, "scaling")).name());
            if((int)get(im, "align") != Align.center) kv("align", get(im, "align") + "");
        }
        if(e instanceof Table t){
            if(!(t instanceof Button) && t.getBackground() != null) kv("background", drawable(t.getBackground()));
            if(t.getAlign() != Align.center) kv("align", t.getAlign() + "");
            float mt = (float)get(t, "marginTop"), ml = (float)get(t, "marginLeft"), mb = (float)get(t, "marginBot"), mr = (float)get(t, "marginRight");
            if(mt != Float.NEGATIVE_INFINITY || ml != Float.NEGATIVE_INFINITY || mb != Float.NEGATIVE_INFINITY || mr != Float.NEGATIVE_INFINITY) kv("margin", unset(mt) + "," + unset(ml) + "," + unset(mb) + "," + unset(mr));
            if(t.getClip()) kv("clip", "");
            if(!(boolean)get(t, "round")) kv("noRound", "");
        }
        if(e instanceof Button b){
            if(b.isChecked()) kv("checked", "");
            if(b.isDisabled()) kv("disabled", "");
            if(get(b, "disabledProvider") != null) kv("disabledProvider", "");
            Button.ButtonStyle s = b.getStyle();
            kv("style", drawable(s.up) + "," + drawable(s.down) + "," + drawable(s.over) + "," + drawable(s.checked) + "," + drawable(s.checkedOver) + "," + drawable(s.disabled));
            if(s.pressedOffsetX != 0 || s.pressedOffsetY != 0 || s.unpressedOffsetX != 0 || s.unpressedOffsetY != 0 || s.checkedOffsetX != 0 || s.checkedOffsetY != 0) kv("offsets", num(s.pressedOffsetX) + "," + num(s.pressedOffsetY) + "," + num(s.unpressedOffsetX) + "," + num(s.unpressedOffsetY) + "," + num(s.checkedOffsetX) + "," + num(s.checkedOffsetY));
        }
        if(e instanceof TextButton b){
            TextButton.TextButtonStyle s = b.getStyle();
            kv("textStyle", font(s.font) + "," + s.fontColor + "," + s.downFontColor + "," + s.overFontColor + "," + s.checkedFontColor + "," + s.checkedOverFontColor + "," + s.disabledFontColor);
        }
        if(e instanceof CheckBox b){
            CheckBox.CheckBoxStyle s = b.getStyle();
            kv("checkStyle", drawable(s.checkboxOn) + "," + drawable(s.checkboxOff) + "," + drawable(s.checkboxOver) + "," + drawable(s.checkboxOnDisabled) + "," + drawable(s.checkboxOffDisabled) + "," + drawable(s.checkboxOnOver));
        }
        if(e instanceof ImageButton b){
            ImageButton.ImageButtonStyle s = b.getStyle();
            kv("imageStyle", drawable(s.imageUp) + "," + drawable(s.imageDown) + "," + drawable(s.imageOver) + "," + drawable(s.imageChecked) + "," + drawable(s.imageCheckedOver) + "," + drawable(s.imageDisabled));
            kv("imageColors", s.imageUpColor + "," + s.imageCheckedColor + "," + s.imageDownColor + "," + s.imageOverColor + "," + s.imageDisabledColor);
        }
        if(e instanceof TextField f){
            kv("text", str(f.getText()));
            if(f.getMessageText() != null) kv("message", str(f.getMessageText()));
            if((int)get(f, "maxLength") != 0) kv("maxLength", get(f, "maxLength") + "");
            if((int)get(f, "textHAlign") != Align.left) kv("align", get(f, "textHAlign") + "");
            if(f.isDisabled()) kv("disabled", "");
            if(get(f, "validator") != null) kv("validator", f.isValid() + "");
            if(get(f, "filter") != null) kv("filter", "");
            if(get(f, "listener") != null) kv("typed", "");
            TextField.TextFieldStyle s = f.getStyle();
            kv("fieldStyle", font(s.font) + "," + s.fontColor + "," + s.focusedFontColor + "," + s.disabledFontColor + "," + drawable(s.background) + "," + drawable(s.focusedBackground) + "," + drawable(s.disabledBackground) + "," + drawable(s.invalidBackground) + "," + drawable(s.cursor) + "," + drawable(s.selection) + "," + font(s.messageFont) + "," + s.messageFontColor);
        }
        if(e instanceof ProgressBar p){
            kv("range", num3(p.getMinValue()) + "," + num3(p.getMaxValue()) + "," + num3(p.getStepSize()) + "," + num3(p.getValue()));
            if(p.isDisabled()) kv("disabled", "");
            if(p.isVertical()) kv("vertical", "");
            ProgressBar.ProgressBarStyle s = p.getStyle();
            kv("barStyle", drawable(s.background) + "," + drawable(s.disabledBackground) + "," + drawable(s.knob) + "," + drawable(s.disabledKnob) + "," + drawable(s.knobBefore) + "," + drawable(s.knobAfter));
        }
        if(e instanceof ScrollPane p){
            kv("scroll", num(p.getScrollX()) + "," + num(p.getScrollY()) + "," + num(p.getMaxX()) + "," + num(p.getMaxY()));
            StringBuilder b = new StringBuilder();
            for(String f : new String[]{"disableX", "disableY", "vScrollOnRight", "hScrollOnBottom", "cancelTouchFocus", "flickScroll", "fadeScrollBars", "smoothScrolling", "overscrollX", "overscrollY", "forceScrollX", "forceScrollY", "clamp", "scrollbarsOnTop", "variableSizeKnobs", "clip"}) b.append((boolean)get(p, f) ? '1' : '0');
            kv("flags", b.toString());
            ScrollPane.ScrollPaneStyle s = p.getStyle();
            kv("paneStyle", drawable(s.background) + "," + drawable(s.corner) + "," + drawable(s.hScroll) + "," + drawable(s.hScrollKnob) + "," + drawable(s.vScroll) + "," + drawable(s.vScrollKnob));
        }
        if(e instanceof Dialog d){
            kv("dialog", (d.isMovable() ? "movable," : "") + (d.isModal() ? "modal," : "") + (d.isResizable() ? "resizable," : "") + (d.isCentered() ? "centered," : ""));
            Dialog.DialogStyle s = d.getStyle();
            kv("dialogStyle", drawable(s.background) + "," + drawable(s.stageBackground) + "," + font(s.titleFont) + "," + s.titleFontColor);
        }
        if(e instanceof Collapser c) kv("collapser", c.isCollapsed() + "," + get(c, "enforceMinSize") + "," + get(c, "autoAnimate") + "," + (get(c, "collapsedFunc") != null) + "," + num3((float)get(c, "seconds")));
        if(e instanceof Bar b) kv("bar", str(get(b, "name") + "") + "," + num3((float)get(b, "value")) + "," + num3((float)get(b, "blink")) + "," + get(b, "blinkColor") + "," + get(b, "outlineColor") + "," + num((float)get(b, "outlineRadius")));
        if(table != null){
            Cell<?> cell = null;
            for(Cell<?> c : table.getCells()) if(c.get() == e) cell = c;
            if(cell != null) cell(cell);
        }
        if(!e.visible) kv("hidden", "");
        dump.write(line.append('\n').toString());
        for(arc.scene.event.EventListener l : e.getListeners()) if(l instanceof Tooltip t) element(t.container, depth + 1, null, "tooltip:");
        if(!e.visible) return;
        if(e instanceof Table t){
            for(Cell<?> c : t.getCells()){
                if(c.get() == null){
                    line.setLength(0);
                    for(int i = 0; i < depth + 1; i++) line.append(' ');
                    line.append("(empty)");
                    cell(c);
                    dump.write(line.append('\n').toString());
                }
            }
        }
        if(e instanceof Group g) for(Element c : g.getChildren()) element(c, depth + 1, e instanceof Table t ? t : null, "");
    }

    static void cell(Cell<?> c){
        StringBuilder b = new StringBuilder();
        b.append(get(c, "column")).append(',').append(get(c, "row"));
        float minW = (float)get(c, "minWidth"), minH = (float)get(c, "minHeight"), maxW = (float)get(c, "maxWidth"), maxH = (float)get(c, "maxHeight");
        if(minW != Float.NEGATIVE_INFINITY || minH != Float.NEGATIVE_INFINITY) b.append(" min=").append(unset(minW)).append(',').append(unset(minH));
        if(maxW != Float.NEGATIVE_INFINITY || maxH != Float.NEGATIVE_INFINITY) b.append(" max=").append(unset(maxW)).append(',').append(unset(maxH));
        float pt = (float)get(c, "padTop"), pl = (float)get(c, "padLeft"), pb = (float)get(c, "padBottom"), pr = (float)get(c, "padRight");
        if(pt != 0 || pl != 0 || pb != 0 || pr != 0) b.append(" pad=").append(num(pt)).append(',').append(num(pl)).append(',').append(num(pb)).append(',').append(num(pr));
        float fx = (float)get(c, "fillX"), fy = (float)get(c, "fillY");
        if(fx != 0 || fy != 0) b.append(" fill=").append(num(fx)).append(',').append(num(fy));
        int ex = (int)get(c, "expandX"), ey = (int)get(c, "expandY"), al = (int)get(c, "align"), cs = (int)get(c, "colspan");
        if(ex != 0 || ey != 0) b.append(" expand=").append(ex).append(',').append(ey);
        if(al != 0 && al != Align.center) b.append(" align=").append(al);
        if(cs != 1) b.append(" colspan=").append(cs);
        if((boolean)get(c, "uniformX") || (boolean)get(c, "uniformY")) b.append(" uniform=").append(get(c, "uniformX")).append(',').append(get(c, "uniformY"));
        if((boolean)get(c, "endRow")) b.append(" endRow");
        kv("cell", b.toString());
    }

    static void kv(String key, String value){
        line.append('\t').append(key);
        if(!value.isEmpty()) line.append('=').append(value);
    }

    static String str(String s){
        return "\"" + s.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", "\\t").replace("\r", "\\r") + "\"";
    }

    static String unset(float f){
        return f == Float.NEGATIVE_INFINITY ? "-" : num(f);
    }

    static String num(float f){
        if(Float.isNaN(f) || Float.isInfinite(f)) return f + "";
        long r = Math.round(f * 10.0);
        return (r < 0 ? "-" : "") + Math.abs(r) / 10 + "." + Math.abs(r) % 10;
    }

    static String num3(float f){
        if(Float.isNaN(f) || Float.isInfinite(f)) return f + "";
        long r = Math.round(f * 1000.0);
        String d = Math.abs(r) % 1000 + "";
        return (r < 0 ? "-" : "") + Math.abs(r) / 1000 + "." + "000".substring(d.length()) + d;
    }

    static String className(Element e){
        Class<?> c = e.getClass();
        while(c.isAnonymousClass()) c = c.getSuperclass();
        return c.getSimpleName();
    }

    /** the names of the icons and of the style drawables */
    static IdentityHashMap<Drawable, String> names;

    static String drawable(Drawable d){
        if(d == null) return "null";
        if(names == null){
            names = new IdentityHashMap<>();
            for(var e : Icon.icons) names.put(e.value, e.key);
            for(Field f : Styles.class.getFields()){
                try{
                    if(Drawable.class.isAssignableFrom(f.getType())) names.put((Drawable)f.get(null), f.getName());
                }catch(Exception e){
                    throw new RuntimeException(e);
                }
            }
        }
        if(names.containsKey(d)) return names.get(d);
        String tint = "";
        if(d instanceof TextureRegionDrawable t && ((Color)get(t, "tint")).rgba8888() != -1) tint = "~" + get(t, "tint");
        if(d instanceof NinePatchDrawable t && t.getPatch() != null && t.getPatch().getColor().rgba8888() != -1) tint = "~" + t.getPatch().getColor();
        if(d instanceof BaseDrawable b && b.getName() != null) return b.getName() + tint;
        if(d instanceof TextureRegionDrawable t){
            TextureRegion r = t.getRegion();
            if(r instanceof AtlasRegion a) return a.name + tint;
            return r == null ? "region(null)" : "region(" + r.width + "x" + r.height + ")" + tint;
        }
        Class<?> c = d.getClass();
        while(c.isAnonymousClass()) c = c.getSuperclass();
        return c.getSimpleName() + tint;
    }

    static String font(Font f){
        if(f == null) return "null";
        for(Field l : Fonts.class.getFields()){
            try{
                if(l.getType() == Font.class && l.get(null) == f) return l.getName();
            }catch(Exception ignored){}
        }
        return "font";
    }

    static HashMap<String, Field> fields = new HashMap<>();

    static String target(Object o){
        return o instanceof Unit u ? "unit#" + u.id : o instanceof Building b ? b.block.name + "@" + b.tile.x + "," + b.tile.y : o == null ? "null" : "other";
    }

    static Object get(Object o, Class<?> type, String field){
        // (a subclass can have a field of the same name)
        try{
            Field f = type.getDeclaredField(field);
            f.setAccessible(true);
            return f.get(o);
        }catch(ReflectiveOperationException e){
            throw new RuntimeException(e);
        }
    }

    static Object get(Object o, String name){
        Field f = fields.computeIfAbsent(o.getClass().getName() + "." + name, k -> {
            for(Class<?> c = o.getClass(); c != null; c = c.getSuperclass()){
                try{
                    Field r = c.getDeclaredField(name);
                    r.setAccessible(true);
                    return r;
                }catch(NoSuchFieldException ignored){}
            }
            throw new RuntimeException("no field " + name + " in " + o.getClass());
        });
        try{
            return f.get(o);
        }catch(IllegalAccessException e){
            throw new RuntimeException(e);
        }
    }
}

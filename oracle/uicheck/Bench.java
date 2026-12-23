import arc.math.*;
import arc.math.geom.*;
import arc.struct.*;
import arc.util.*;
import mindustry.content.*;
import mindustry.entities.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.graphics.*;
import mindustry.maps.Map;
import mindustry.type.*;
import mindustry.world.*;
import mindustry.world.blocks.*;
import mindustry.world.blocks.defense.turrets.*;
import mindustry.world.blocks.environment.*;
import mindustry.world.blocks.legacy.*;
import mindustry.world.blocks.production.*;
import mindustry.world.blocks.storage.*;
import mindustry.world.blocks.units.*;

import static mindustry.Vars.*;

/**
 * A test bench on an empty map: every block with what it needs around it, every turret with every ammo in front of enemies, every unit against the same one.
 * The same as mindustry/core/src/test_bench.rs, for the actions `empty`, `benches`, `turrets` and `fights` of the tours.
 */
public class Bench{
    /** `empty:<width>,<height>`: a map of sand, with a core of each team in two corners. */
    static void empty(int width, int height){
        logic.reset();
        // (nothing of the last scene: the entities that wait for their pool would take ids)
        Groups.updatePooling();
        Reflect.set(EntityGroup.class, "lastId", 0);
        state.rules.attackMode = true;
        world.loadGenerator(width, height, tiles -> {
            for(int x = 0; x < width; x++) for(int y = 0; y < height; y++) tiles.set(x, y, new Tile(x, y, content.block("sand-floor"), Blocks.air, Blocks.air));
            tiles.get(8, 8).setBlock(content.block("core-nucleus"), Team.sharded, 0);
            tiles.get(width - 9, height - 9).setBlock(content.block("core-nucleus"), Team.crux, 0);
        });
        state.map = new Map(StringMap.of("name", "bench"));
        logic.play();
        Mathf.rand.setSeed(7);
        mindustry.logic.GlobalVars.rand.setSeed(7);
        Time.setInternalTime(1000);
        // (the effects out of the view are not created: the view must be the same)
        Reflect.set(mindustry.core.Renderer.class, renderer, "camerascale", 4f);
        for(String f : new String[]{"shakeIntensity", "shakeTime", "shakeReduction"}) Reflect.set(mindustry.core.Renderer.class, renderer, f, 0f);
        renderer.setScale(4f);
        arc.Core.camera.position.set(64, 64);
    }

    static String num(float f){
        return f == (long)f ? "" + (long)f : "" + f;
    }

    /** `effects:<from>,<count>`: every effect, with the data that it draws. */
    static void effects(int from, int count){
        for(int i = from; i < Math.min(from + count, Effect.all.size); i++){
            float x = (20 + (i - from) % 12 * 9) * tilesize, y = (6 + (i - from) / 12 * 8) * tilesize;
            Effect e = Effect.all.get(i);
            UiTour.event("effect " + i + " lifetime=" + num(e.lifetime) + " clip=" + num(e.clip) + " layer=" + num(e.layer) + " delay=" + num(e.startDelay) + " rotation=" + num(e.baseRotation) + " follow=" + e.followParent + e.rotWithParent);
            Object data = null;
            Vec2 to = new Vec2(x + 32, y + 24);
            Unit unit = null;
            if(e == Fx.unitControl || e == Fx.unitDespawn || e == Fx.unitShieldBreak){
                unit = UnitTypes.dagger.create(Team.sharded);
                unit.set(x, y);
                data = unit;
            }else if(e == Fx.blockCrash || e == Fx.coreBuildBlock || e == Fx.upgradeCore || e == Fx.healBlockFull) data = Blocks.scatter;
            else if(e == Fx.unitSpawn || e == Fx.unitAssemble) data = UnitTypes.dagger;
            else if(e == Fx.unitSpirit || e == Fx.itemTransfer || e == Fx.pointBeam || e == Fx.regenSuppressSeek || e == Fx.chainLightning || e == Fx.chainEmp) data = to;
            else if(e == Fx.lightning) data = Seq.with(new Vec2(x, y), new Vec2(x + 16, y + 9), new Vec2(x + 25, y - 4), new Vec2(x + 40, y + 12));
            else if(e == Fx.payloadDeposit) data = new mindustry.world.blocks.units.UnitAssembler.YeetData(to, UnitTypes.dagger);
            else if(e == Fx.unitWreck) data = UnitTypes.dagger.fullIcon;
            else if(e == Fx.dropItem) data = Items.copper;
            else if(e == Fx.lancerLaserShootSmoke) data = 40f;
            else if(e == Fx.shieldBreak) data = new mindustry.entities.abilities.ForceFieldAbility(20f, 1f, 1f, 1f, 6, 15f);
            else if(e == Fx.legDestroy) data = new mindustry.entities.LegDestroyData(new Vec2(x, y), to, Blocks.duo.region);
            else if(e == Fx.debugLine) data = new Vec2[]{new Vec2(x, y), to};
            else if(e == Fx.debugRect) data = new Rect(x, y, 30, 20);
            e.at(x, y, 25f, Pal.accent, data);
        }
    }

    static Seq<Block> blocks(){
        return content.blocks().select(b -> b.hasBuilding() && !b.isStatic() && !(b instanceof CoreBlock) && !(b instanceof ConstructBlock) && !(b instanceof LegacyBlock));
    }

    /** `benches:<from>,<count>`: blocks with everything they need, in rows. */
    static void benches(int from, int count){
        Seq<Block> list = blocks();
        int row = (world.width() - 36) / 14;
        for(int i = from; i < Math.min(from + count, list.size); i++) bench(list.get(i), 24 + (i - from) % row * 14, 10 + (i - from) / row * 14, -1);
    }

    /** `turrets:<from>,<count>`: every turret with every ammo, a wall and units of the other team in front of it. */
    static void turrets(int from, int count){
        Seq<Block> list = new Seq<>();
        IntSeq variants = new IntSeq();
        for(Block b : content.blocks()){
            if(!(b instanceof BaseTurret)) continue;
            int n = b instanceof ItemTurret t ? t.ammoTypes.size : b instanceof LiquidTurret t ? t.ammoTypes.size : b instanceof ContinuousLiquidTurret t ? t.ammoTypes.size : 1;
            for(int k = 0; k < n; k++){
                list.add(b);
                variants.add(k);
            }
        }
        int row = (world.width() - 36) / 26;
        for(int i = from; i < Math.min(from + count, list.size); i++){
            int x = 24 + (i - from) % row * 26, y = 10 + (i - from) / row * 16;
            bench(list.get(i), x, y, variants.get(i));
            world.tile(x + 11, y).setBlock(content.block("thorium-wall-large"), Team.crux, 0);
            UnitTypes.fortress.spawn(Team.crux, (x + 13) * tilesize, (y + 3) * tilesize);
            UnitTypes.zenith.spawn(Team.crux, (x + 13) * tilesize, (y - 3) * tilesize);
        }
    }

    /** `fights:<from>,<count>`: every unit against the same unit of the other team. */
    static void fights(int from, int count){
        Seq<UnitType> list = content.units().select(u -> !u.internal && !u.hidden);
        int row = (world.width() - 36) / 46;
        for(int i = from; i < Math.min(from + count, list.size); i++){
            int x = 34 + (i - from) % row * 46, y = 14 + (i - from) / row * 24;
            list.get(i).spawn(Team.sharded, x * tilesize, y * tilesize);
            list.get(i).spawn(Team.crux, (x + 16) * tilesize, (y + 1) * tilesize);
        }
    }

    /**
     * `scene:<name>`: the blocks of `scenes/<name>.txt`, next to the steps. One line for each: `<block> <x> <y> [<rotation> [<config>]]`, or
     * `team <name>` (for the next lines), `fill <block> <x1> <y1> <x2> <y2> [<rotation> [<config>]]`, `floor|overlay <block> <x1> <y1> <x2> <y2>`,
     * `unit <type> <x> <y>`, `items <x> <y> <item> <amount>`, `liquid <x> <y> <liquid> <amount>`, `config <x> <y> <config>` (once everything is placed).
     * What the player does: `be <unit> <x> <y>` (controls a new unit), `move <x> <y>`, `plan <block> <x> <y> [<rotation> [<config>]]`, `break <x> <y>`,
     * `mine <x> <y>`, `request <x> <y> <item> <amount>`, `deposit <x> <y>`, `drop <angle>`, `pickup <x> <y>`, `pickunit`, `unload`, `tap <x> <y>`,
     * `rotate <x> <y> <true|false>`, `control <x> <y>`, `leave`; for all the units of the team: `command <x> <y> [queue]`, `attack <x> <y>`, `order <command>`,
     * `stance <stance> <true|false>`; `rally <x> <y> <to x> <to y>` for a factory.
     * The world: `weather <name> <intensity %> <duration>`, `status <effect> <duration>` (for all the units), `rule <name> <value>`. One line alone: the action `do:<line>`.
     */
    static void scene(arc.files.Fi file){
        team = Team.sharded;
        for(String line : file.readString().split("\n")){
            line = line.trim();
            if(!line.isEmpty() && !line.startsWith("#")) line(line, file);
        }
    }

    static Team team = Team.sharded;

    static void line(String line, arc.files.Fi file){
            Player player = mindustry.Vars.player;
            String[] w = line.split(" +");
            int x1 = w.length > 2 && w[1].matches("-?[0-9]+") && w[2].matches("-?[0-9]+") ? num(w[1]) : 0, y1 = x1 == 0 ? 0 : num(w[2]);
            Building at = x1 == 0 ? null : world.build(x1, y1);
            int[] units = team.data().units.select(Unit::isCommandable).mapInt(u -> u.id).toArray();
            switch(w[0]){
                case "be" -> {
                    Unit unit = content.unit(w[1]).spawn(player.team(), num(w[2]) * tilesize, num(w[3]) * tilesize);
                    Call.unitControl(player, unit);
                }
                case "move" -> player.unit().set(x1 * tilesize, y1 * tilesize);
                case "plan" -> player.unit().addBuild(new mindustry.entities.units.BuildPlan(num(w[2]), num(w[3]), w.length > 4 ? num(w[4]) : 0, named(w[1]), w.length > 5 ? config(w[5], file) : null));
                case "break" -> player.unit().addBuild(new mindustry.entities.units.BuildPlan(x1, y1));
                case "mine" -> player.unit().mineTile = world.tile(x1, y1);
                case "request" -> Call.requestItem(player, at, content.item(w[3]), num(w[4]));
                case "deposit" -> Call.transferInventory(player, at);
                case "drop" -> Call.dropItem(num(w[1]));
                case "pickup" -> Call.requestBuildPayload(player, at);
                case "pickunit" -> control.input.tryPickupPayload();
                case "unload" -> {
                    if(player.unit() instanceof Payloadc) Call.requestDropPayload(player, player.x, player.y);
                }
                case "tap" -> Call.tileTap(player, world.tile(x1, y1));
                case "trace" -> {
                    // the program of a processor, an instruction at a time
                    var l = (mindustry.world.blocks.logic.LogicBlock.LogicBuild)at;
                    String before = "";
                    for(int k = 0; k < num(w[3]); k++){
                        int at1 = (int)l.executor.counter.numval;
                        l.executor.runOnce();
                        l.executor.yield = false;
                        String after = UiTour.logicVars(l);
                        UiTour.event("trace " + x1 + "," + y1 + " " + k + " line " + at1 + (after.equals(before) ? "" : " " + after));
                        before = after;
                    }
                }
                case "rotate" -> Call.rotateBlock(player, at, w[3].equals("true"));
                case "control" -> Call.buildingControlSelect(player, at);
                case "leave" -> Call.unitClear(player);
            case "possess" -> {
                Unit closest = null;
                for(Unit u : Groups.unit){
                    if(u.team == player.team() && !u.isPlayer() && (closest == null || u.dst(x1 * 8, y1 * 8) < closest.dst(x1 * 8, y1 * 8))) closest = u;
                }
                Call.unitControl(player, closest);
            }
                case "command" -> Call.commandUnits(player, units, null, null, new Vec2(x1 * tilesize, y1 * tilesize), w.length > 3, true);
                case "attack" -> Call.commandUnits(player, units, at, null, null, false, true);
                case "order" -> Call.setUnitCommand(player, units, content.unitCommands().find(c -> c.name.equals(w[1])));
                case "stance" -> Call.setUnitStance(player, units, content.unitStances().find(c -> c.name.equals(w[1])), w[2].equals("true"));
                case "weather" -> ((Weather)content.getByName(mindustry.ctype.ContentType.weather, w[1])).create(num(w[2]) / 100f, num(w[3]));
                case "status" -> {
                    for(Unit u : Groups.unit) u.apply(content.getByName(mindustry.ctype.ContentType.status, w[1]), num(w[2]));
                }
                case "rule" -> {
                    Object old = Reflect.get(state.rules, w[1]);
                    Reflect.set(state.rules, w[1], old instanceof Boolean ? (Object)w[2].equals("true") : old instanceof Integer ? (Object)num(w[2]) : (Object)Float.parseFloat(w[2]));
                }
                case "rally" -> Call.commandBuilding(player, new int[]{at.pos()}, new Vec2(num(w[3]) * tilesize, num(w[4]) * tilesize));
                case "team" -> team = Structs.find(Team.all, t -> t.name.equals(w[1]));
                case "fill" -> {
                    Block block = named(w[1]);
                    for(int x = num(w[2]); x <= num(w[4]); x += block.size) for(int y = num(w[3]); y <= num(w[5]); y += block.size) put(block, x, y, team, w, 6);
                }
                case "floor", "overlay" -> {
                    for(int x = num(w[2]); x <= num(w[4]); x++) for(int y = num(w[3]); y <= num(w[5]); y++){
                        if(w[0].equals("floor")) world.tile(x, y).setFloor((Floor)named(w[1]));
                        else world.tile(x, y).setOverlay(named(w[1]));
                    }
                }
                case "unit" -> content.unit(w[1]).spawn(team, num(w[2]) * tilesize, num(w[3]) * tilesize);
                case "items" -> world.build(num(w[1]), num(w[2])).items.add(content.item(w[3]), num(w[4]));
                case "liquid" -> world.build(num(w[1]), num(w[2])).liquids.add(content.liquid(w[3]), num(w[4]));
                case "config" -> world.build(num(w[1]), num(w[2])).configureAny(config(w[3], file));
                default -> put(named(w[0]), num(w[1]), num(w[2]), team, w, 3);
            }
    }

    /** `gen:<planet>,<from>,<step>[,rules|tiles]`: generates the sectors `from`, `from + step`… and writes a line for each, with the hashes of the tiles and of the rules. */
    static String generate(Sector sector, String details){
        logic.reset();
        Mathf.rand.setSeed(7);
        String name = "sector " + sector.planet.name + "-" + sector.id;
        try{
            WorldParams params = new WorldParams();
            params.saveInfo = false;
            world.loadSector(sector, params);
        }catch(Throwable e){
            return name + " failed: " + e.getClass().getSimpleName();
        }
        long floor = seed, overlay = seed, block = seed, build = seed;
        int builds = 0;
        for(Tile t : world.tiles){
            floor = mix(floor, t.floorID());
            overlay = mix(overlay, t.overlayID());
            block = mix(block, t.blockID());
            if(t.build != null && t.isCenter()){
                builds++;
                build = mix(mix(mix(build, t.pos()), t.build.team.id), t.build.rotation);
                if(t.build.items != null) for(Item item : content.items()) build = mix(build, t.build.items.get(item));
            }
        }
        String rules = mindustry.io.JsonIO.write(state.rules);
        long hash = seed;
        for(int i = 0; i < rules.length(); i++) hash = mix(hash, rules.charAt(i));
        return String.format("%s %dx%d floor=%016x overlay=%016x block=%016x builds=%d:%016x rules=%016x rand=%016x resources=%s", name, world.width(), world.height(), floor, overlay, block, builds, build, hash, Mathf.rand.getState(0), sector.info.resources.toString(",", c -> c.name)) + (details.equals("rules") ? " " + rules : details.equals("tiles") ? tiles() : "");
    }

    /** The floor, the overlay and the block of each tile. */
    static String tiles(){
        StringBuilder s = new StringBuilder();
        for(Tile t : world.tiles) s.append(' ').append(t.floorID()).append(',').append(t.overlayID()).append(',').append(t.blockID());
        return s.toString();
    }

    static final long seed = 0xcbf29ce484222325L;

    static long mix(long hash, int value){
        return (hash ^ value) * 0x100000001b3L;
    }

    static int num(String s){
        return Integer.parseInt(s);
    }

    static Block named(String name){
        Block b = content.block(name);
        if(b == null) throw new RuntimeException("block " + name);
        return b;
    }

    static void put(Block block, int x, int y, Team team, String[] w, int i){
        world.tile(x, y).setBlock(block, team, w.length > i ? num(w[i]) : 0);
        if(w.length > i + 1) world.build(x, y).configureAny(config(w[i + 1], null));
    }

    static Object config(String s, arc.files.Fi file){
        String[] p = s.split(":", 2);
        return switch(p[0]){
            case "item" -> content.item(p[1]);
            case "liquid" -> content.liquid(p[1]);
            case "block" -> named(p[1]);
            case "unit" -> content.unit(p[1]);
            case "point" -> point(p[1]);
            case "points" -> new Seq<>(p[1].split(";")).map(Bench::point).toArray(Point2.class);
            case "int" -> num(p[1]);
            case "bool" -> p[1].equals("true");
            case "text" -> p[1].replace('_', ' ');
            // a processor: the code of the file, linked to the buildings of the points
            case "code" -> {
                String[] c = p[1].split(";");
                Seq<mindustry.world.blocks.logic.LogicBlock.LogicLink> links = new Seq<>();
                for(int i = 1; i < c.length; i++){
                    String[] l = c[i].split(",");
                    links.add(new mindustry.world.blocks.logic.LogicBlock.LogicLink(num(l[1]), num(l[2]), l[0], true));
                }
                yield mindustry.world.blocks.logic.LogicBlock.compress(file.sibling(c[0]).readString(), links);
            }
            default -> throw new RuntimeException("config " + s);
        };
    }

    static Point2 point(String s){
        String[] p = s.split(",");
        return new Point2(num(p[0]), num(p[1]));
    }

    /** A block with sources of what it accepts around it (only the item or liquid number `variant`, if it is not -1). */
    static void bench(Block block, int x, int y, int variant){
        Tile tile = world.tile(x, y);
        Team team = Team.sharded;
        if(block instanceof BeamDrill || block instanceof WallCrafter){
            for(int dx = 0; dx < 3; dx++){
                for(int dy = -block.size; dy <= block.size; dy++){
                    Tile wall = world.tile(x + block.size / 2 + 1 + dx, y + dy);
                    wall.setBlock(content.block("sand-wall"));
                    wall.setOverlay(content.block("ore-wall-beryllium"));
                }
            }
        }
        // the first floor on which it can be placed (ores, water, vents…)
        for(Block floor : content.blocks()){
            if(block.canPlaceOn(tile, team, 0)) break;
            if(floor instanceof Floor f && !f.isOverlay() && !floor.isAir()) tile.getLinkedTilesAs(block, t -> t.setFloor(f));
        }
        tile.setBlock(block, team, 0);
        Building build = tile.build;
        if(build == null) return;
        if(block instanceof UnitFactory f) build.configureAny(f.plans.first().unit);

        Point2[] edges = Edges.getEdges(block.size);
        int size = Math.min(block.size, 3), edge = 0;
        Seq<Item> items = content.items().select(i -> build.acceptItem(build, i));
        Seq<Liquid> liquids = content.liquids().select(l -> build.acceptLiquid(build, l));
        int maxItems = items.size > 6 ? 2 : Math.min(items.size, size * 2), maxLiquids = Math.min(liquids.size, liquids.size > 3 ? 1 : size);
        boolean liquidAmmo = variant != -1 && (block instanceof LiquidTurret || block instanceof ContinuousLiquidTurret);
        for(int i = 0; i < maxItems; i++){
            if(variant == -1 || i == 0) place(build, edges[edge++], "item-source", items.get(variant == -1 || liquidAmmo ? i : variant % items.size));
        }
        for(int i = 0; i < maxLiquids; i++){
            if(variant == -1 || i == 0) place(build, edges[edge++], "liquid-source", liquids.get(liquidAmmo ? variant % liquids.size : i));
        }
        if(block.consumesPower) place(build, edges[edge++], "power-source", null);
        else if(block.outputsPower) place(build, edges[edge++], "battery", null);
        if(edge < edges.length - 1){
            place(build, edges[edges.length - 1], "item-void", null);
            place(build, edges[edges.length - 2], "liquid-void", null);
        }
    }

    static void place(Building near, Point2 p, String block, Object config){
        Tile tile = world.tile(near.tile.x + p.x, near.tile.y + p.y);
        tile.setBlock(content.block(block), near.team, 0);
        if(config != null) tile.build.configureAny(config);
    }
}

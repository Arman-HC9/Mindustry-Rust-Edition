import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.maps.filters.*;
import mindustry.maps.filters.GenerateFilter.*;
import mindustry.world.*;

/** Map generation filters applied in sequence on a 48x40 world; the block/floor/overlay ids after each filter. */
public class FiltersOracle{
    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        Items.load();
        StatusEffects.load();
        Liquids.load();
        Bullets.load();
        UnitTypes.load();
        Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        mindustry.gen.Groups.init();
        int w = 48, h = 40;
        Vars.world.loadGenerator(w, h, tiles -> {
            for(int x = 0; x < w; x++){
                for(int y = 0; y < h; y++){
                    tiles.set(x, y, new Tile(x, y, (x * 7 + y * 3) % 11 == 0 ? Blocks.sand : Blocks.stone, Blocks.air, (x + y) % 13 == 0 ? Blocks.stoneWall : Blocks.air));
                }
            }
        });
        Tiles tiles = Vars.world.tiles;

        TerrainFilter terrain = new TerrainFilter(); terrain.seed = 5;
        NoiseFilter noise = new NoiseFilter(); noise.seed = 3; noise.target = Blocks.stone; noise.floor = Blocks.darksand;
        OreFilter ore = new OreFilter(); ore.seed = 7; ore.threshold = 0.6f;
        ScatterFilter scatter = new ScatterFilter(); scatter.seed = 9; scatter.block = Blocks.boulder; scatter.chance = 0.05f;
        DistortFilter distort = new DistortFilter(); distort.seed = 11;
        MedianFilter median = new MedianFilter();
        BlendFilter blend = new BlendFilter();
        OreMedianFilter oreMedian = new OreMedianFilter();
        RiverNoiseFilter river = new RiverNoiseFilter(); river.seed = 13; river.scl = 20f; river.threshold = 0.2f; river.threshold2 = 0.4f;
        ClearFilter clear = new ClearFilter(); clear.target = Blocks.boulder;

        MirrorFilter mirror = new MirrorFilter(); mirror.angle = 30;
        MirrorFilter mirror2 = new MirrorFilter(); mirror2.angle = 90; mirror2.axisX = 0.3f;
        MirrorFilter mirror3 = new MirrorFilter(); mirror3.rotate = true;

        SpawnPathFilter path = new SpawnPathFilter(); path.block = Blocks.stoneWall; path.radius = 2;

        GenerateFilter[] filters = {terrain, noise, ore, scatter, distort, median, blend, oreMedian, river, clear, mirror, mirror2, mirror3, path};
        GenerateInput in = new GenerateInput();
        tiles.getn(5, 5).setOverlay(Blocks.spawn);
        tiles.getn(40, 30).setOverlay(Blocks.spawn);
        tiles.getn(20, 36).setOverlay(Blocks.spawn);
        tiles.getn(24, 20).setBlock(Blocks.coreShard, mindustry.game.Team.sharded);
        for(GenerateFilter f : filters){
            in.begin(w, h, (x, y) -> tiles.getn(x, y));
            f.apply(tiles, in);
            System.out.println("# " + f.simpleName() + " buffered=" + f.isBuffered() + " post=" + f.isPost() + " icon=" + (int)f.icon());
            for(int y = 0; y < h; y++){
                StringBuilder s = new StringBuilder();
                for(int x = 0; x < w; x++){
                    Tile t = tiles.getn(x, y);
                    s.append(t.blockID()).append('/').append(t.floorID()).append('/').append(t.overlayID()).append(' ');
                }
                System.out.println(s.toString().trim());
            }
        }
    }
}

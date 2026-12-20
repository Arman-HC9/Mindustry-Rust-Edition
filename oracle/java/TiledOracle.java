import arc.*;
import arc.files.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.maps.*;
import arc.maps.TileLayer.Cell;
import arc.maps.loaders.*;
import arc.maps.loaders.XmlReader.*;
import arc.maps.objects.*;
import arc.mock.*;

import java.nio.file.*;
import java.util.*;

/** arc tiled: XmlReader and TmxMapLoader.loadTilemap on oracle/tiled_map.tmx (textures on a mock GL). */
public class TiledOracle extends TmxMapLoader{
    static StringBuilder out = new StringBuilder();

    TiledOracle(){
        super(Fi::new);
    }

    static void p(Object... values){
        for(int i = 0; i < values.length; i++){
            if(i > 0) out.append(' ');
            out.append(values[i]);
        }
        out.append('\n');
    }

    static String props(MapProperties props){
        StringBuilder b = new StringBuilder("{");
        Iterator<String> keys = props.getKeys();
        while(keys.hasNext()){
            String k = keys.next();
            b.append(k).append('=').append(String.valueOf((Object)props.get(k))).append(';');
        }
        return b.append('}').toString();
    }

    static void layer(MapLayer l, String indent){
        p(indent + "layer", l.name, l.getClass().getSimpleName(), l.opacity, l.visible, l.getOffsetX(), l.getOffsetY(), l.getRenderOffsetX(), l.getRenderOffsetY(), props(l.properties));
        if(l instanceof TileLayer){
            TileLayer t = (TileLayer)l;
            StringBuilder b = new StringBuilder();
            for(int y = 0; y < t.height; y++){
                for(int x = 0; x < t.width; x++){
                    Cell c = t.getCell(x, y);
                    b.append(c == null ? "-" : c.tile.id + ":" + c.flipHorizontally + ":" + c.flipVertically + ":" + c.rotation).append(' ');
                }
            }
            p(indent + " cells", t.tileWidth, t.tileHeight, b);
        }else if(l instanceof MapGroupLayer){
            for(MapLayer c : ((MapGroupLayer)l).layers) layer(c, indent + "  ");
        }else if(l instanceof ImageLayer){
            ImageLayer i = (ImageLayer)l;
            p(indent + " image", i.x, i.y, i.region.width, i.region.height);
        }
        for(MapObject o : l.objects) object(o, indent + " ");
    }

    static void object(MapObject o, String indent){
        String shape = "";
        if(o instanceof RectangleMapObject) shape = ((RectangleMapObject)o).rect.toString();
        if(o instanceof EllipseMapObject){ var e = ((EllipseMapObject)o).ellipse; shape = e.x + "," + e.y + "," + e.width + "," + e.height; }
        if(o instanceof PolygonMapObject){ var q = ((PolygonMapObject)o).polygon; shape = q.getX() + "," + q.getY() + Arrays.toString(q.getVertices()); }
        if(o instanceof PolylineMapObject){ var q = ((PolylineMapObject)o).polyline; shape = q.getX() + "," + q.getY() + Arrays.toString(q.getVertices()); }
        if(o instanceof TileMapObject){
            TileMapObject t = (TileMapObject)o;
            shape = t.tile.id + "," + t.flipHorizontally + "," + t.flipVertically + "," + t.x + "," + t.y + "," + t.scaleX + "," + t.scaleY + "," + t.rotation + "," + t.textureRegion.u + "," + t.textureRegion.u2;
        }
        p(indent + "object", o.getClass().getSimpleName(), o.name, o.visible, shape, props(o.properties));
    }

    public static void main(String[] args) throws Exception{
        Core.gl = Core.gl20 = new MockGL20();
        String text = new String(java.nio.file.Files.readAllBytes(Paths.get("oracle/tiled_map.tmx")), "UTF-8");

        XmlReader reader = new XmlReader();
        Xml root = reader.parse("<a x=\"1\"><b>t &amp; u<![CDATA[<raw>]]></b><!-- c --><c y='2' z=\"3\"/>tail</a>");
        p("xml", root.toString().replace('\n', '|').replace('\t', '_'));
        p("xmlget", root.get("x"), root.get("b"), root.getChildByName("c").getIntAttribute("z"), root.getChildByNameRecursive("c").getAttribute("y"),
            root.getChildrenByNameRecursively("c").size, root.hasChild("d"), root.getText());

        TiledOracle loader = new TiledOracle();
        Map<String, Texture> textures = new HashMap<>();
        ImageResolver resolver = name -> {
            int w = name.endsWith("sheet.png") ? 54 : name.endsWith("a.png") ? 10 : name.endsWith("b.png") ? 7 : 30;
            int h = name.endsWith("sheet.png") ? 30 : name.endsWith("a.png") ? 12 : name.endsWith("b.png") ? 5 : 20;
            p("resolve", name);
            return new TextureRegion(textures.computeIfAbsent(name, n -> new Texture(new Pixmap(w, h))));
        };
        loader.root = loader.xml.parse(text);
        TiledMap map = loader.loadTilemap(loader.root, new Fi("maps/level/tiled_map.tmx"), resolver);
        p("map", props(map.properties));
        for(TileSet ts : map.tilesets){
            p("tileset", ts.name, ts.size(), props(ts.getProperties()));
            for(int id = 0; id < 40; id++){
                MapTile t = ts.get(id);
                if(t == null) continue;
                p(" tile", t.id, t.offsetX, t.offsetY, t.region.getX(), t.region.getY(), t.region.width, t.region.height, props(t.getProperties()));
                for(MapObject o : t.getObjects()) object(o, "  ");
            }
        }
        for(MapLayer l : map.layers) layer(l, "");
        p("getLayer", map.getLayer("objects").name, map.getLayer("nope"));
        System.out.print(out);
    }
}

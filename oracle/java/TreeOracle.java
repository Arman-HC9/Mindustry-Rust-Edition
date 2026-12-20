import arc.*;
import arc.files.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.Font.*;
import arc.input.*;
import arc.math.geom.*;
import arc.mock.*;
import arc.scene.*;
import arc.scene.event.*;
import arc.scene.style.*;
import arc.scene.ui.*;
import arc.scene.ui.Button.*;
import arc.scene.ui.CheckBox.*;
import arc.scene.ui.ImageButton.*;
import arc.scene.ui.Label.*;
import arc.scene.ui.TextButton.*;
import arc.scene.ui.TreeElement.*;
import arc.scene.ui.layout.*;
import arc.struct.*;
import arc.util.*;

public class TreeOracle{
    static String f(float v){ return Float.toString(v); }

    static void p(String s){ System.out.println(s); }

    static class RecBatch extends Batch{
        @Override
        protected void draw(Texture texture, float[] v, int offset, int count){
            StringBuilder b = new StringBuilder("V " + count + ":");
            for(int i = offset; i < offset + Math.min(count, 10); i++) b.append(' ').append(f(v[i]));
            p(b.toString());
        }

        @Override
        protected void draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation){
            p("R " + f(x) + " " + f(y) + " " + f(width) + " " + f(height) + " c=" + f(colorPacked));
        }

        @Override
        protected void flush(){
        }
    }

    static BaseDrawable drawable(String name, float w, float h, float pad){
        TextureRegionDrawable d = new TextureRegionDrawable(Core.atlas.find("white"));
        d.setName(name);
        d.setMinWidth(w);
        d.setMinHeight(h);
        d.setLeftWidth(pad);
        d.setRightWidth(pad);
        d.setTopHeight(pad);
        d.setBottomHeight(pad);
        return d;
    }

    static void bounds(String name, Element e){
        p(name + " " + f(e.x) + "," + f(e.y) + " " + f(e.getWidth()) + "x" + f(e.getHeight()) + " pref " + f(e.getPrefWidth()) + "x" + f(e.getPrefHeight()) + " min " + f(e.getMinWidth()) + "x" + f(e.getMinHeight()));
    }

    static void click(Scene scene, Element e){
        Vec2 v = e.localToStageCoordinates(new Vec2(e.getWidth() / 2f, e.getHeight() / 2f));
        p("click " + e + " at " + f(v.x) + "," + f(v.y) + " " + scene.touchDown((int)v.x, (int)v.y, 0, KeyCode.mouseLeft) + " " + scene.touchUp((int)v.x, (int)v.y, 0, KeyCode.mouseLeft));
    }

    public static void main(String[] args){
        Core.app = new MockApplication(){
            @Override
            public ApplicationType getType(){
                return ApplicationType.desktop;
            }
        };
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics(){
            @Override
            public int getWidth(){
                return 800;
            }

            @Override
            public int getHeight(){
                return 600;
            }
        };
        Core.input = new MockInput();
        Core.batch = new RecBatch();
        Texture tex = new Texture(new Pixmap(128, 64));
        TextureAtlas atlas = new TextureAtlas();
        atlas.addRegion("white", tex, 1, 1, 1, 1);
        Core.atlas = atlas;

        FontData data = new FontData(new Fi("oracle/data/test.fnt"), false);
        Font font = new Font(data, Seq.with(new TextureRegion(tex, 0, 0, 64, 64), new TextureRegion(tex, 64, 0, 64, 64)), true);

        Scene scene = new Scene();
        Core.scene = scene;
        scene.getCamera().update();
        scene.addStyle(LabelStyle.class, new LabelStyle(font, Color.white));
        TreeStyle style = new TreeStyle(drawable("plus", 6, 6, 0), drawable("minus", 8, 4, 0), drawable("sel", 1, 1, 0));
        style.over = drawable("over", 1, 1, 0);

        TreeElement tree = new TreeElement(style);
        tree.changed(() -> p("changed " + tree.getSelection().size()));
        Label la = new Label("aa"), lb = new Label("bAB"), lb1 = new Label("ab"), lb2 = new Label("x"), lc = new Label("ll");
        TreeElementNode a = new TreeElementNode(la);
        TreeElementNode b = new TreeElementNode(lb);
        TreeElementNode b1 = new TreeElementNode(lb1);
        TreeElementNode b2 = new TreeElementNode(lb2);
        b2.setIcon(drawable("icon", 5, 12, 0));
        b.add(b1).add(b2);
        TreeElementNode c = new TreeElementNode(lc);
        c.children(add -> add.get(new TreeElementNode(new Label("lazy"))));
        tree.add(a);
        tree.add(b);
        tree.add(c);
        tree.setBounds(10, 10, 100, 120);
        scene.add(tree);
        p("pref " + f(tree.getPrefWidth()) + "x" + f(tree.getPrefHeight()) + " indent " + f(tree.getIndentSpacing()) + " children " + tree.getChildren().size);
        tree.layout();
        dump(new Element[]{la, lb, lb1, lb2, lc}, a, b, b1, b2, c);
        b.setExpanded(true);
        c.expandAll();
        tree.invalidate();
        tree.layout();
        p("pref " + f(tree.getPrefWidth()) + "x" + f(tree.getPrefHeight()) + " children " + tree.getChildren().size + " level " + b2.getLevel() + " " + c.getChildren().size);
        dump(new Element[]{la, lb, lb1, lb2, lc}, a, b, b1, b2, c);
        for(int y = 0; y < 120; y += 13){
            TreeElementNode n = tree.getNodeAt(y);
            p("at " + y + " " + (n == a ? "a" : n == b ? "b" : n == b1 ? "b1" : n == b2 ? "b2" : n == c ? "c" : n == null ? "null" : "lazy"));
        }
        click(scene, tree, lb1);
        p("sel " + tree.getSelection().size() + " " + tree.getSelection().contains(b1));
        click(scene, tree, la);
        p("sel " + tree.getSelection().size() + " " + tree.getSelection().contains(a) + " " + tree.getSelection().contains(b1));
        float ex = tree.x + lb.x - 3, ey = tree.y + lb.y + 2;
        p("toggle " + scene.touchDown((int)ex, (int)ey, 0, KeyCode.mouseLeft) + " " + scene.touchUp((int)ex, (int)ey, 0, KeyCode.mouseLeft) + " " + b.isExpanded());
        tree.layout();
        dump(new Element[]{la, lb, lb1, lb2, lc}, a, b, b1, b2, c);
        p("mouse " + scene.mouseMoved((int)(tree.x + 50), (int)(tree.y + lc.y + 2)) + " over " + (tree.getOverNode() == c));
        p("# draw");
        scene.draw();
        b.setExpanded(true);
        b.remove(b1);
        tree.remove(a);
        tree.invalidate();
        tree.layout();
        p("removed children " + tree.getChildren().size + " roots " + tree.getRootNodes().size);
        dump(new Element[]{lb, lb2, lc}, b, b2, c);
    }

    static void dump(Element[] els, TreeElementNode... nodes){
        StringBuilder s = new StringBuilder("nodes");
        for(int i = 0; i < nodes.length; i++){
            TreeElementNode n = nodes[i];
            s.append(" ").append(f(els[i].x)).append(",").append(f(els[i].y)).append(":").append(f(n.getHeight())).append(n.isExpanded() ? "+" : "").append(n.getTree() == null ? "!" : "");
        }
        p(s.toString());
    }

    static void click(Scene scene, TreeElement tree, Element n){
        float x = tree.x + n.x + 2, y = tree.y + n.y + 2;
        p("click " + scene.touchDown((int)x, (int)y, 0, KeyCode.mouseLeft) + " " + scene.touchUp((int)x, (int)y, 0, KeyCode.mouseLeft));
    }
}

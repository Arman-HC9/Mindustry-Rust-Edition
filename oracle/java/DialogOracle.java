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
import arc.scene.ui.Dialog.*;
import arc.scene.ui.layout.*;
import arc.struct.*;
import arc.util.*;

public class DialogOracle{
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
        DialogStyle style = new DialogStyle();
        style.background = drawable("dbg", 20, 20, 5);
        style.titleFont = font;
        style.stageBackground = drawable("stage", 1, 1, 0);
        scene.addStyle(DialogStyle.class, style);

        Dialog dialog = new Dialog("Ab");
        dialog.cont.add(new Label("aaBB")).size(80, 30);
        dialog.buttons.add(new Label("bA"));
        dialog.shown(() -> p("shown"));
        dialog.hidden(() -> p("hidden"));
        p("isShown " + dialog.isShown());
        dialog.show(scene, null);
        p("isShown " + dialog.isShown() + " focus " + (scene.getKeyboardFocus() == dialog));
        bounds("dialog", dialog);
        scene.act(0.1f);
        bounds("dialog acted", dialog);
        bounds("title", dialog.title);
        bounds("titleTable", dialog.titleTable);
        bounds("cont", dialog.cont);
        bounds("buttons", dialog.buttons);
        p("hit " + scene.hit(5, 5, true) + " " + scene.hit(dialog.x + 10, dialog.y + 10, true));
        p("# draw");
        scene.draw();

        dialog.setMovable(true);
        dialog.setCentered(false);
        float tx = dialog.x + dialog.getWidth() / 2f, ty = dialog.y + dialog.getHeight() - 2;
        p("move " + scene.touchDown((int)tx, (int)ty, 0, KeyCode.mouseLeft) + " " + dialog.isDragging() + " " + scene.touchDragged((int)tx + 30, (int)ty - 20, 0) + " " + scene.touchUp((int)tx + 30, (int)ty - 20, 0, KeyCode.mouseLeft));
        bounds("moved", dialog);
        dialog.setResizable(true);
        float rx = dialog.x + dialog.getWidth() - 2, ry = dialog.y + 2;
        p("resize " + scene.touchDown((int)rx, (int)ry, 0, KeyCode.mouseLeft) + " " + scene.touchDragged((int)rx + 40, (int)ry - 10, 0) + " " + scene.touchUp((int)rx + 40, (int)ry - 10, 0, KeyCode.mouseLeft));
        bounds("resized", dialog);
        dialog.setPosition(-50, 700);
        scene.act(0.1f);
        bounds("kept", dialog);
        dialog.hide(null);
        p("isShown " + dialog.isShown() + " focus " + scene.getKeyboardFocus());
    }
}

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
import arc.scene.ui.ScrollPane.*;
import arc.scene.ui.Slider.*;
import arc.scene.ui.layout.*;
import arc.struct.*;
import arc.util.*;

public class HelperOracle{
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
        ButtonStyle bs = new ButtonStyle(drawable("up", 20, 10, 2), drawable("down", 22, 11, 3), null);
        bs.pressedOffsetX = 1;
        scene.addStyle(ButtonStyle.class, bs);
        TextButtonStyle tbs = new TextButtonStyle(drawable("tup", 10, 10, 4), null, drawable("tchecked", 12, 12, 4), font);
        tbs.fontColor = Color.red;
        tbs.overFontColor = Color.blue;
        scene.addStyle(TextButtonStyle.class, tbs);
        CheckBoxStyle cbs = new CheckBoxStyle();
        cbs.font = font;
        cbs.checkboxOff = drawable("off", 8, 8, 0);
        cbs.checkboxOn = drawable("on", 9, 9, 0);
        scene.addStyle(CheckBoxStyle.class, cbs);
        ImageButtonStyle ibs = new ImageButtonStyle(drawable("iup", 30, 30, 5), null, null, null, null, null);
        scene.addStyle(ImageButtonStyle.class, ibs);

        ScrollPaneStyle sps = new ScrollPaneStyle();
        sps.vScrollKnob = drawable("knob", 4, 8, 0);
        scene.addStyle(ScrollPaneStyle.class, sps);
        SliderStyle ss = new SliderStyle();
        ss.background = drawable("sbg", 10, 4, 1);
        ss.knob = drawable("sknob", 6, 6, 0);
        scene.addStyle(SliderStyle.class, ss);

        Table root = new Table();
        root.setBounds(0, 0, 400, 300);
        scene.add(root);
        TextButton imgButton = root.button("ab", drawable("icon", 7, 7, 0), () -> p("img clicked")).get();
        TextButton centerButton = root.buttonCenter("AB", drawable("icon2", 6, 6, 0), 9, () -> {}).get();
        root.row();
        TextButton rowButton = root.buttonRow("lab", drawable("icon3", 5, 5, 0), () -> {}).get();
        Label colored = root.add("Ba", Color.green).get();
        Label scaled = root.add("ab", 2f).get();
        root.row();
        CheckBox check = root.check("ax", 14, true, b -> p("checked " + b)).get();
        Slider slider = root.slider(0, 10, 0.5f, 3.2f, v -> p("moved " + f(v))).width(80).get();
        root.row();
        ScrollPane pane = root.pane(t -> {
            for(int i = 0; i < 6; i++) t.add("ab" + i).row();
        }).height(30).scrollX(false).get();
        Stack stack = root.stack(new Label("x"), new Label("AB")).get();
        Element rect = root.rect((x, y, w, h) -> p("rect " + f(x) + "," + f(y) + " " + f(w) + "x" + f(h))).size(12, 7).get();
        root.row();
        Image image = root.image(drawable("img", 11, 5, 0), Color.blue).get();
        Label wrapped = root.labelWrap("ab ab ab ab").width(25).get();
        root.layout();
        bounds("imgButton", imgButton);
        p("imgButton cells " + imgButton.getCells().size + " first " + imgButton.getCells().first().get());
        bounds("centerButton", centerButton);
        bounds("rowButton", rowButton);
        p("rowButton cells " + rowButton.getCells().size);
        bounds("colored", colored);
        p("colored color " + colored.getStyle().fontColor);
        bounds("scaled", scaled);
        bounds("check", check);
        p("check " + check.isChecked());
        bounds("slider", slider);
        p("slider " + f(slider.getValue()));
        bounds("pane", pane);
        p("pane disabledX " + pane.isScrollingDisabledX() + " scrollY " + pane.isScrollY());
        bounds("stack", stack);
        bounds("rect", rect);
        bounds("image", image);
        p("image color " + image.color);
        bounds("wrapped", wrapped);
        p("# draw");
        Core.batch = new Batch(){
            @Override
            protected void draw(Texture texture, float[] v, int offset, int count){
            }

            @Override
            protected void draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation){
            }

            @Override
            protected void flush(){
            }
        };
        scene.draw();
        Vec2 v = check.localToStageCoordinates(new Vec2(2, 2));
        p("click check " + scene.touchDown((int)v.x, (int)v.y, 0, KeyCode.mouseLeft) + " " + scene.touchUp((int)v.x, (int)v.y, 0, KeyCode.mouseLeft));
        v = imgButton.localToStageCoordinates(new Vec2(3, 3));
        p("click img " + scene.touchDown((int)v.x, (int)v.y, 0, KeyCode.mouseLeft) + " " + scene.touchUp((int)v.x, (int)v.y, 0, KeyCode.mouseLeft));
    }
}

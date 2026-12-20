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
import arc.scene.ui.layout.*;
import arc.struct.*;
import arc.util.*;

public class WidgetOracle{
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

        Label label = new Label("AB ab");
        bounds("label", label);
        Label wrap = new Label("ab ab ab ab ab ab ab");
        wrap.setWrap(true);
        Label big = new Label("lix\nAB");
        big.setFontScale(2f);
        big.setAlignment(Align.right);
        TextButton tb = new TextButton("Click");
        bounds("textbutton", tb);
        CheckBox cb = new CheckBox("chk");
        bounds("checkbox", cb);
        ImageButton ib = new ImageButton(drawable("icon", 12, 14, 0), ibs);
        bounds("imagebutton", ib);
        Image img = new Image(drawable("img", 16, 8, 0), Scaling.fit);
        Stack stack = new Stack(new Image(), new Label("st"));
        bounds("stack", stack);
        Button plain = new Button();
        bounds("button", plain);

        Table root = new Table();
        root.setFillParent(true);
        root.top().left();
        root.add(label).pad(3);
        root.add(wrap).width(30);
        root.row();
        root.add(big).colspan(2).growX();
        root.row();
        root.add(tb).size(60, 20);
        root.add(cb);
        root.row();
        root.add(ib);
        root.add(img).size(40, 30);
        root.row();
        root.add(stack).size(25);
        root.add(plain);
        scene.add(root);
        scene.act(0f);
        root.validate();
        for(Element e : new Element[]{label, wrap, big, tb, cb, ib, img, stack, plain, tb.getLabel(), cb.getImage(), ib.getImage()}) bounds(e.toString(), e);
        p("wrap layout " + f(wrap.getGlyphLayout().width) + "x" + f(wrap.getGlyphLayout().height));
        p("img image " + f(img.getImageX()) + "," + f(img.getImageY()) + " " + f(img.getImageWidth()) + "x" + f(img.getImageHeight()));

        tb.changed(() -> p("changed tb checked=" + tb.isChecked()));
        cb.changed(() -> p("changed cb checked=" + cb.isChecked()));
        click(scene, tb);
        click(scene, cb);
        click(scene, cb);
        plain.setDisabled(true);
        plain.changed(() -> p("changed plain"));
        click(scene, plain);
        p("plain checked " + plain.isChecked());

        TextButton r1 = new TextButton("r1"), r2 = new TextButton("r2"), r3 = new TextButton("r3");
        ButtonGroup<TextButton> group = new ButtonGroup<>(r1, r2, r3);
        p("group " + r1.isChecked() + " " + r2.isChecked() + " " + r3.isChecked() + " idx " + group.getCheckedIndex());
        r2.setChecked(true);
        p("group " + r1.isChecked() + " " + r2.isChecked() + " " + r3.isChecked() + " idx " + group.getCheckedIndex());
        r2.setChecked(false);
        p("group " + r1.isChecked() + " " + r2.isChecked() + " " + r3.isChecked() + " idx " + group.getCheckedIndex());
        group.setChecked("r3");
        p("group " + r1.isChecked() + " " + r2.isChecked() + " " + r3.isChecked() + " idx " + group.getCheckedIndex());
        group.uncheckAll();
        p("group " + r1.isChecked() + " " + r2.isChecked() + " " + r3.isChecked() + " idx " + group.getCheckedIndex());

        label.setText("@missing.key");
        p("label text " + label.getText());
        p(root.toString());

        p("# draw");
        scene.mouseMoved(5, 5);
        scene.act(0f);
        scene.draw();
    }
}

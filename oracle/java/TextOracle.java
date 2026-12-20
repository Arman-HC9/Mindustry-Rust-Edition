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
import arc.scene.ui.TextField.*;
import arc.scene.ui.layout.*;
import arc.struct.*;
import arc.util.*;

public class TextOracle{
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

        TextFieldStyle style = new TextFieldStyle();
        style.font = font;
        style.fontColor = Color.white;
        style.focusedFontColor = Color.green;
        style.background = drawable("bg", 10, 10, 3);
        style.cursor = drawable("cursor", 2, 2, 0);
        style.selection = drawable("sel", 1, 1, 0);
        style.messageFontColor = Color.gray;
        scene.addStyle(TextFieldStyle.class, style);

        TextField field = new TextField("abAB");
        field.setPosition(50, 50);
        scene.add(field);
        field.changed(() -> p("changed " + field.getText()));
        field.setTextFieldListener((tf, c) -> p("typed " + (int)c));
        state("init", field);
        p("focus " + scene.setKeyboardFocus(field));
        field.setCursorPosition(2);
        p("type " + scene.keyTyped('x') + " " + scene.keyTyped('l') + " " + scene.keyTyped(' ') + " " + scene.keyTyped((char)7));
        state("typed", field);
        p("bs " + scene.keyTyped((char)8));
        state("backspace", field);
        p("left " + scene.keyDown(KeyCode.left) + " " + scene.keyUp(KeyCode.left));
        p("del " + scene.keyTyped((char)127));
        state("delete", field);
        p("home " + scene.keyDown(KeyCode.home) + " end " + scene.keyDown(KeyCode.end));
        state("homeEnd", field);
        field.setSelection(1, 3);
        state("selection", field);
        p("typeOverSel " + scene.keyTyped('M'));
        state("replaced", field);
        field.selectAll();
        state("all", field);
        field.paste("ba\nbi\rA", true);
        state("paste", field);
        field.appendText("xx");
        state("append", field);
        field.setMaxLength(8);
        p("max " + scene.keyTyped('i') + " " + scene.keyTyped('i'));
        state("maxLength", field);
        field.setMaxLength(0);
        field.setFilter(TextFieldFilter.digitsOnly);
        p("filter " + scene.keyTyped('a'));
        state("filtered", field);
        field.setFilter(null);
        field.setText("abba lAB Mia");
        field.setWidth(60);
        field.layout();
        field.setCursorPosition(12);
        state("long", field);

        p("# draw focused");
        field.setSelection(2, 6);
        scene.draw();
        p("# click");
        Vec2 v = field.localToStageCoordinates(new Vec2(20, 5));
        p("down " + scene.touchDown((int)v.x, (int)v.y, 0, KeyCode.mouseLeft) + " up " + scene.touchUp((int)v.x, (int)v.y, 0, KeyCode.mouseLeft));
        state("clicked", field);
        p("dragsel " + scene.touchDown((int)v.x, (int)v.y, 0, KeyCode.mouseLeft) + " " + scene.touchDragged((int)v.x + 25, (int)v.y, 0) + " " + scene.touchUp((int)v.x + 25, (int)v.y, 0, KeyCode.mouseLeft));
        state("dragged", field);

        field.setPasswordMode(true);
        field.setPasswordCharacter('x');
        p("# draw password");
        scene.setKeyboardFocus(null);
        scene.draw();
        field.setPasswordMode(false);
        field.setText("");
        field.setMessageText("ABba");
        p("# draw message " + field.getMessageText());
        scene.draw();
        field.setAlignment(Align.right);
        field.setText("ab");
        p("# draw right");
        scene.draw();

        TextField second = new TextField("b");
        second.setPosition(50, 10);
        scene.add(second);
        field.setText("aa");
        p("focus2 " + scene.setKeyboardFocus(field));
        p("tab " + scene.keyTyped('\t'));
        p("focused " + (scene.getKeyboardFocus() == second));

        TextArea area = new TextArea("ab\nAB");
        area.setBounds(200, 200, 40, 60);
        scene.add(area);
        area.layout();
        p("area lines " + area.getLines() + " showing " + area.getLinesShowing() + " pref " + f(area.getPrefWidth()) + "x" + f(area.getPrefHeight()));
        p("focus3 " + scene.setKeyboardFocus(area));
        area.setCursorPosition(6);
        p("type " + scene.keyTyped('\n') + " " + scene.keyTyped('a') + " " + scene.keyTyped('b') + " " + scene.keyTyped('l') + " " + scene.keyTyped('M') + " " + scene.keyTyped('M') + " " + scene.keyTyped('a'));
        p("# draw area typed");
        scene.draw();
        areaState("typed", area);
        p("up " + scene.keyDown(KeyCode.up) + " " + scene.keyUp(KeyCode.up));
        scene.draw();
        areaState("up", area);
        p("up " + scene.keyDown(KeyCode.up) + " " + scene.keyUp(KeyCode.up));
        scene.draw();
        areaState("up2", area);
        p("down " + scene.keyDown(KeyCode.down) + " " + scene.keyUp(KeyCode.down));
        scene.draw();
        areaState("down", area);
        p("end " + scene.keyDown(KeyCode.end) + " home " + scene.keyDown(KeyCode.home));
        scene.draw();
        areaState("homeEnd", area);
        p("right " + scene.keyDown(KeyCode.right) + " " + scene.keyUp(KeyCode.right));
        areaState("right", area);
        area.setPrefRows(3);
        p("prefRows " + f(area.getPrefHeight()));
        area.setText("aaaa bbbb aaaa bbbb aaaa bbbb");
        area.setCursorPosition(29);
        area.setSelection(3, 20);
        p("# draw area");
        scene.draw();
        areaState("wrapped", area);
        Vec2 av = area.localToStageCoordinates(new Vec2(12, 30));
        p("click " + scene.touchDown((int)av.x, (int)av.y, 0, KeyCode.mouseLeft) + " " + scene.touchUp((int)av.x, (int)av.y, 0, KeyCode.mouseLeft));
        areaState("clicked", area);
    }

    static void state(String label, TextField t){
        p(label + " text='" + t.getText() + "' cursor " + t.getCursorPosition() + " sel " + t.getSelectionStart() + " '" + t.getSelection() + "' pref " + f(t.getPrefWidth()) + "x" + f(t.getPrefHeight()) + " valid " + t.isValid());
    }

    static void areaState(String label, TextArea t){
        p(label + " text='" + t.getText().replace("\n", "\\n") + "' cursor " + t.getCursorPosition() + " sel '" + t.getSelection().replace("\n", "\\n") + "' lines " + t.getLines() + " line " + t.getCursorLine() + " first " + t.getFirstLineShowing() + " showing " + t.getLinesShowing() + " cx " + f(t.getCursorX()) + " cy " + f(t.getCursorY()));
    }
}

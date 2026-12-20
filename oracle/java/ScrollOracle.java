import arc.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.input.*;
import arc.math.geom.*;
import arc.mock.*;
import arc.scene.*;
import arc.scene.style.*;
import arc.scene.ui.*;
import arc.scene.ui.ScrollPane.*;
import arc.scene.ui.layout.*;

public class ScrollOracle{
    static String f(float v){ return Float.toString(v); }

    static void p(String s){ System.out.println(s); }

    static class RecBatch extends Batch{
        @Override
        protected void draw(Texture texture, float[] v, int offset, int count){
            p("V " + count + " " + f(v[offset]) + " " + f(v[offset + 1]));
        }

        @Override
        protected void draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation){
            p("R " + f(x) + " " + f(y) + " " + f(width) + " " + f(height) + " c=" + f(colorPacked));
        }

        @Override
        protected void flush(){
        }
    }

    static TextureRegionDrawable drawable(float w, float h, float pad){
        TextureRegionDrawable d = new TextureRegionDrawable(Core.atlas.find("white"));
        d.setMinWidth(w);
        d.setMinHeight(h);
        d.setLeftWidth(pad);
        d.setRightWidth(pad);
        d.setTopHeight(pad);
        d.setBottomHeight(pad);
        return d;
    }

    static void state(String label, ScrollPane pane){
        p(label + " scroll " + pane.isScrollX() + "," + pane.isScrollY() + " amount " + f(pane.getScrollX()) + "," + f(pane.getScrollY())
        + " visual " + f(pane.getVisualScrollX()) + "," + f(pane.getVisualScrollY()) + " max " + f(pane.getMaxX()) + "," + f(pane.getMaxY())
        + " area " + f(pane.getScrollWidth()) + "x" + f(pane.getScrollHeight()) + " pct " + f(pane.getScrollPercentX()) + "," + f(pane.getScrollPercentY())
        + " widget " + f(pane.getWidget().x) + "," + f(pane.getWidget().y) + " " + f(pane.getWidget().getWidth()) + "x" + f(pane.getWidget().getHeight())
        + " pref " + f(pane.getPrefWidth()) + "x" + f(pane.getPrefHeight()));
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
        Texture tex = new Texture(new Pixmap(16, 16));
        TextureAtlas atlas = new TextureAtlas();
        atlas.addRegion("white", tex, 1, 1, 1, 1);
        Core.atlas = atlas;

        Scene scene = new Scene();
        Core.scene = scene;
        scene.getCamera().update();
        ScrollPaneStyle style = new ScrollPaneStyle();
        style.background = drawable(10, 10, 2);
        style.vScroll = drawable(6, 6, 0);
        style.vScrollKnob = drawable(6, 12, 0);
        style.hScroll = drawable(5, 5, 0);
        style.hScrollKnob = drawable(10, 5, 0);
        scene.addStyle(ScrollPaneStyle.class, style);

        Table content = new Table();
        for(int i = 0; i < 20; i++){
            content.add(new Spacer(() -> 120f, () -> 18f)).pad(1);
            content.row();
        }
        ScrollPane pane = new ScrollPane(content);
        pane.setBounds(100, 100, 100, 150);
        scene.add(pane);
        scene.act(0f);
        pane.validate();
        state("init", pane);

        p("wheel " + scene.mouseMoved(150, 170));
        scene.act(0.016f);
        p("scrolled " + scene.scrolled(0, 2));
        state("wheel", pane);
        for(int i = 0; i < 5; i++){
            scene.act(0.05f);
            state("smooth" + i, pane);
        }

        pane.layout();
        p("knob drag " + scene.touchDown(196, 240, 0, KeyCode.mouseLeft));
        p("drag " + scene.touchDragged(196, 200, 0));
        p("up " + scene.touchUp(196, 200, 0, KeyCode.mouseLeft));
        state("knob", pane);

        pane.scrollTo(0, 10, 50, 20);
        state("scrollTo", pane);
        pane.scrollTo(0, 300, 50, 20, true, true);
        state("scrollToCenter", pane);
        pane.fling(1f, 0, -300);
        for(int i = 0; i < 4; i++){
            scene.act(0.1f);
            state("fling" + i, pane);
        }
        pane.setScrollYForce(-30);
        scene.act(0.1f);
        state("overscroll", pane);

        pane.setScrollingDisabled(true, false);
        pane.invalidate();
        pane.validate();
        state("disabledX", pane);
        pane.setFadeScrollBars(true);
        pane.validate();
        state("fade", pane);
        scene.act(0.5f);
        scene.act(0.7f);

        p("# draw");
        scene.draw();
        p("hit " + scene.hit(195, 150, true) + " " + scene.hit(150, 150, true));
    }
}

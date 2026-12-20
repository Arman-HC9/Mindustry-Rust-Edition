import arc.*;
import arc.graphics.*;
import arc.input.*;
import arc.math.*;
import arc.math.geom.*;
import arc.mock.*;
import arc.scene.*;
import arc.scene.actions.*;
import arc.scene.event.*;
import arc.util.*;

public class SceneOracle{
    static String f(float v){ return Float.toString(v); }

    static void p(String s){ System.out.println(s); }

    static Element named(String name, float x, float y, float w, float h){
        Element e = new Element();
        e.name = name;
        e.setBounds(x, y, w, h);
        return e;
    }

    static void listen(Element e){
        e.addCaptureListener(ev -> {
            p("capture " + e.name + " " + ev.getClass().getSimpleName() + (ev instanceof InputEvent ? " " + ev : "") + " target=" + ev.targetActor);
            return false;
        });
        e.addListener(ev -> {
            if(ev instanceof InputEvent){
                InputEvent ie = (InputEvent)ev;
                Vec2 c = ie.toCoordinates(e, new Vec2());
                p("listen " + e.name + " " + ie + " target=" + ev.targetActor + " local=" + f(c.x) + "," + f(c.y) + " related=" + ie.relatedActor);
            }else{
                p("listen " + e.name + " " + ev.getClass().getSimpleName() + " target=" + ev.targetActor);
            }
            return false;
        });
    }

    static String hit(Scene s, float x, float y){
        Element e = s.hit(x, y, true);
        return e == null ? "null" : e.toString();
    }

    public static void main(String[] args){
        Core.app = new MockApplication(){
            @Override
            public ApplicationType getType(){
                return ApplicationType.desktop;
            }
        };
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
        Core.gl = Core.gl20 = new MockGL20();
        Scene scene = new Scene();
        Core.scene = scene;
        scene.act(0f);
        p("viewport " + scene.getViewport().getScreenX() + " " + scene.getViewport().getScreenY() + " " + scene.getViewport().getScreenWidth() + " " + scene.getViewport().getScreenHeight() + " cam " + f(scene.getCamera().position.x) + "," + f(scene.getCamera().position.y));
        scene.getCamera().update();
        p("size " + f(scene.getWidth()) + " " + f(scene.getHeight()) + " root " + f(scene.root.getWidth()) + " " + f(scene.root.getHeight()));

        Group g = new Group(){};
        g.name = "g";
        g.setBounds(100, 100, 200, 200);
        Element a = named("a", 10, 10, 50, 50);
        Element b = named("b", 40, 40, 50, 50);
        g.addChild(a);
        g.addChild(b);
        scene.add(g);
        Element c = named("c", 500, 300, 100, 100);
        c.setOrigin(Align.center);
        c.setRotation(30);
        c.setScale(2f);
        scene.add(c);
        Element d = named("d", 0, 0, 10, 10);
        d.touchable = Touchable.disabled;
        scene.add(d);
        p(scene.root.toString());
        p("z " + a.getZIndex() + " " + b.getZIndex() + " " + c.getZIndex());

        for(float[] pt : new float[][]{{115, 115}, {145, 145}, {170, 170}, {305, 305}, {550, 350}, {560, 260}, {600, 400}, {5, 5}, {455, 300}}){
            p("hit " + f(pt[0]) + "," + f(pt[1]) + " -> " + hit(scene, pt[0], pt[1]));
        }
        Vec2 v = c.localToStageCoordinates(new Vec2(10, 20));
        p("c local->stage " + f(v.x) + "," + f(v.y));
        Vec2 back = c.stageToLocalCoordinates(new Vec2(v));
        p("c stage->local " + f(back.x) + "," + f(back.y));
        Vec2 v2 = b.localToStageCoordinates(new Vec2(1, 2));
        p("b local->stage " + f(v2.x) + "," + f(v2.y));

        listen(scene.root);
        listen(g);
        listen(b);
        int[] clicks = {0};
        b.clicked(() -> {
            clicks[0]++;
            p("clicked b");
        });
        b.addListener(new ChangeListener(){
            @Override
            public void changed(ChangeEvent event, Element actor){
                p("changed " + actor);
            }
        });

        p("# touch on b");
        p("handled " + scene.touchDown(145, 145, 0, KeyCode.mouseLeft));
        p("handled " + scene.touchUp(146, 146, 0, KeyCode.mouseLeft));
        p("clicks " + clicks[0]);
        p("# touch drag out");
        p("handled " + scene.touchDown(145, 145, 0, KeyCode.mouseLeft));
        p("handled " + scene.touchDragged(400, 400, 0));
        p("handled " + scene.touchUp(400, 400, 0, KeyCode.mouseLeft));
        p("clicks " + clicks[0]);
        p("# touch empty");
        p("handled " + scene.touchDown(700, 550, 0, KeyCode.mouseLeft));
        p("handled " + scene.touchUp(700, 550, 0, KeyCode.mouseLeft));
        p("# change");
        b.change();
        p("# mouse");
        p("handled " + scene.mouseMoved(145, 145));
        scene.act(0f);
        p("hover " + scene.getHoverElement());
        scene.mouseMoved(115, 115);
        scene.act(0f);
        p("hover " + scene.getHoverElement());
        scene.mouseMoved(700, 550);
        scene.act(0f);
        p("hover " + scene.getHoverElement());
        p("# keyboard");
        a.addListener(new FocusListener(){
            @Override
            public void keyboardFocusChanged(FocusEvent event, Element element, boolean focused){
                p("focus " + element + " " + focused + " related=" + event.relatedActor);
            }
        });
        b.addListener(new FocusListener(){
            @Override
            public void keyboardFocusChanged(FocusEvent event, Element element, boolean focused){
                p("focus " + element + " " + focused + " related=" + event.relatedActor);
                if(focused) event.cancel();
            }
        });
        p("set a " + scene.setKeyboardFocus(a));
        p("set b " + scene.setKeyboardFocus(b));
        p("focus " + scene.getKeyboardFocus());
        p("key " + scene.keyDown(KeyCode.a));
        p("typed " + scene.keyTyped('x'));
        p("scroll " + scene.scrolled(0, 2));

        p("# actions");
        a.addAction(Actions.sequence(Actions.moveBy(10, 4, 1f), Actions.parallel(Actions.alpha(0.5f, 0.5f), Actions.rotateTo(90, 0.5f, Interp.smooth)), Actions.run(() -> p("ran")), Actions.delay(0.3f, Actions.sizeTo(5, 6, 0.1f))));
        p(a.getActions().first().toString());
        for(int i = 0; i < 12; i++){
            scene.act(0.25f);
            p("t" + i + " " + f(a.x) + "," + f(a.y) + " a=" + f(a.color.a) + " rot=" + f(a.rotation) + " size=" + f(a.getWidth()) + "x" + f(a.getHeight()) + " actions=" + a.getActions().size);
        }
        c.addAction(Actions.forever(Actions.sequence(Actions.scaleBy(1, 1, 0.5f), Actions.scaleTo(2, 2))));
        for(int i = 0; i < 5; i++){
            scene.act(0.3f);
            p("c " + f(c.scaleX) + " " + f(c.scaleY));
        }
        c.clearActions();
        b.addAction(Actions.sequence(Actions.fadeOut(0.2f), Actions.remove()));
        scene.act(0.1f);
        scene.act(0.1f);
        scene.act(0.1f);
        p("b parent " + b.parent + " " + g.getChildren().size);

        p("# remove");
        p("remove a " + a.remove() + " " + a.parent + " " + g.getChildren().size);
        g.addChildAt(0, a);
        g.addChildBefore(a, b);
        p(g.toString());
        g.clearChildren();
        p("cleared " + g.getChildren().size + " " + a.getScene());
    }
}

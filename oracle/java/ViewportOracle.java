import arc.*;
import arc.graphics.*;
import arc.math.*;
import arc.math.geom.*;
import arc.mock.*;
import arc.util.*;
import arc.util.viewport.*;

public class ViewportOracle{
    static void p(String s){ System.out.println(s); }
    static int fb(float f){ return Float.floatToIntBits(f); }
    static String v(Vec2 v){ return fb(v.x) + "," + fb(v.y); }
    static String m(Mat m){
        StringBuilder sb = new StringBuilder();
        for(float f : m.val) sb.append(fb(f)).append(' ');
        return sb.toString().trim();
    }

    static void dump(String name, Viewport vp){
        Camera c = vp.getCamera();
        p(name + " world " + fb(vp.getWorldWidth()) + " " + fb(vp.getWorldHeight()) + " screen " + vp.getScreenX() + " " + vp.getScreenY() + " " + vp.getScreenWidth() + " " + vp.getScreenHeight()
        + " gutters " + vp.getLeftGutterWidth() + " " + vp.getRightGutterX() + " " + vp.getRightGutterWidth() + " " + vp.getBottomGutterHeight() + " " + vp.getTopGutterY() + " " + vp.getTopGutterHeight());
        p(name + " cam " + v(c.position) + " " + fb(c.width) + " " + fb(c.height) + " mat " + m(c.mat) + " inv " + m(c.inv));
        p(name + " proj " + v(vp.project(new Vec2(10f, 20f))) + " unproj " + v(vp.unproject(new Vec2(123f, 456f))) + " screen " + v(vp.toScreenCoordinates(new Vec2(5f, 7f), new Mat().setToTranslation(3f, -2f))));
    }

    public static void main(String[] args){
        Core.graphics = new MockGraphics(){
            @Override public int getWidth(){ return 800; }
            @Override public int getHeight(){ return 600; }
            @Override public int getBackBufferWidth(){ return 800; }
            @Override public int getBackBufferHeight(){ return 600; }
        };
        Core.gl = Core.gl20 = new MockGL20();

        float[][] sizes = {{100f, 50f, 800f, 600f}, {640f, 480f, 800f, 600f}, {3f, 7f, 10f, 10f}, {1000f, 10f, 200f, 300f}, {0.5f, 0.25f, 1f, 3f}, {100f, 100f, 100f, 100f}, {33.3f, 77.7f, 12.1f, 9.9f}};
        for(Scaling s : Scaling.values()){
            for(float[] sz : sizes){
                p("scaling " + s + " " + v(s.apply(sz[0], sz[1], sz[2], sz[3])));
            }
        }

        float[] rounds = {0.5f, -0.5f, 1.5f, -1.5f, 2.5f, 0.49999997f, -0.49999997f, 1e10f, -1e10f, Float.NaN, 8388609.5f, 123.4999f};
        StringBuilder rs = new StringBuilder("round");
        for(float r : rounds) rs.append(' ').append(Math.round(r));
        p(rs.toString());

        Camera cam = new Camera();
        cam.position.set(12.5f, -7.25f);
        cam.resize(320f, 240f);
        p("camera " + m(cam.mat) + " | " + m(cam.inv));
        p("camera proj " + v(cam.project(new Vec2(1f, 2f))) + " " + v(cam.project(3f, 4f)) + " " + v(cam.project(new Vec2(-5f, 6f), 10f, 20f, 300f, 200f)));
        p("camera unproj " + v(cam.unproject(new Vec2(400f, 300f))) + " " + v(cam.unproject(17f, 23f)) + " " + v(cam.unproject(new Vec2(50f, 60f), 10f, 20f, 300f, 200f)));
        Rect r = cam.bounds(new Rect());
        p("camera bounds " + fb(r.x) + " " + fb(r.y) + " " + fb(r.width) + " " + fb(r.height));

        int[][] screens = {{800, 600}, {1920, 1080}, {601, 799}, {333, 333}, {1, 2}};
        for(int[] sc : screens){
            String suffix = sc[0] + "x" + sc[1];
            Viewport[] vps = {new FitViewport(640f, 480f), new FillViewport(640f, 480f), new StretchViewport(300f, 200f), new ScalingViewport(Scaling.none, 500f, 400f), new ScalingViewport(Scaling.bounded, 900f, 300f),
                new ScreenViewport(), new ExtendViewport(400f, 300f), new ExtendViewport(400f, 300f, 450f, 320f), new ExtendViewport(300f, 400f, 0f, 500f)};
            String[] names = {"fit", "fill", "stretch", "none", "bounded", "screen", "extend", "extendmax", "extendmaxh"};
            for(int i = 0; i < vps.length; i++){
                if(vps[i] instanceof ScreenViewport sv && sc[0] == 333) sv.setUnitsPerPixel(2.5f);
                vps[i].update(sc[0], sc[1], i % 2 == 0);
                dump(names[i] + " " + suffix, vps[i]);
            }
        }
    }
}

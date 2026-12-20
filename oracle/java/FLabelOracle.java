import arc.*;
import arc.Application.*;
import arc.files.*;
import arc.flabel.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.Font.*;
import arc.graphics.g2d.GlyphLayout.*;
import arc.mock.*;
import arc.scene.*;
import arc.scene.ui.Label.*;
import arc.struct.*;

/** FLabel: token parsing, char progression, events, effects on glyph offsets and colors (font: oracle/data/test.fnt). */
public class FLabelOracle{
    static String f(float v){ return Float.toString(v); }

    static void p(String s){ System.out.println(s); }

    static class NullBatch extends Batch{
        @Override
        protected void draw(Texture texture, float[] v, int offset, int count){}

        @Override
        protected void draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation){}

        @Override
        protected void flush(){}
    }

    static void state(String name, FLabel l){
        StringBuilder b = new StringBuilder(name + " ended=" + l.hasEnded() + " text='" + l.getText() + "' glyphs:");
        for(GlyphRun run : l.getGlyphLayout().runs){
            b.append(" |");
            for(Glyph g : run.glyphs){
                b.append(' ').append((char)g.id).append(g.xoffset).append(',').append(g.yoffset);
                if(g instanceof FGlyph && ((FGlyph)g).color != null) b.append('#').append(((FGlyph)g).color);
            }
        }
        p(b.toString());
    }

    public static void main(String[] args){
        Core.app = new MockApplication(){
            @Override
            public ApplicationType getType(){
                return ApplicationType.desktop;
            }
        };
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();
        Core.input = new MockInput();
        Core.batch = new NullBatch();
        Texture tex = new Texture(new Pixmap(128, 64));
        FontData data = new FontData(new Fi("oracle/data/test.fnt"), false);
        Font font = new Font(data, Seq.with(new TextureRegion(tex, 0, 0, 64, 64), new TextureRegion(tex, 64, 0, 64, 64)), true);
        Scene scene = new Scene();
        Core.scene = scene;
        scene.addStyle(LabelStyle.class, new LabelStyle(font, Color.white));

        FLabel l = new FLabel("Ab{wave}aBl{/wave} x{wait=0.5}i-{event=go}AB{speed=2}lla[#ff0000]M[]b{fade}ax{/fade}{rainbow}bi{/rainbow} {jump}AB{/jump}{gradient=00ff00;0000ff}lA{/gradient}");
        l.setTypingListener(new FListener(){
            @Override
            public void event(String event){ p("event " + event); }

            @Override
            public void end(){ p("end"); }

            @Override
            public void onChar(char ch){ System.out.print(ch); }
        });
        l.setSize(400, 40);
        p("original '" + l.getOriginalText() + "'");
        for(int i = 0; i < 30; i++){
            l.act(0.05f);
            l.draw();
            System.out.println();
            state("step " + i, l);
        }
        p("original after '" + l.getOriginalText() + "'");
        l.skipToTheEnd();
        l.act(0.05f);
        l.draw();
        System.out.println();
        state("skipped", l);

        l.setVariable("$name", "BAB");
        l.restart("x{v$NAME}x{wind}AbAb{/wind}{ease}ABl{/ease}{blink=ff0000;00ff00}ii{/blink}");
        p("restarted '" + l.getText() + "'");
        for(int i = 0; i < 12; i++){
            l.act(0.1f);
            l.draw();
            System.out.println();
            state("r" + i, l);
        }
    }
}

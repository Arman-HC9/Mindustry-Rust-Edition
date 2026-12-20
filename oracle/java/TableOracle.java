import arc.*;
import arc.mock.*;
import arc.scene.*;
import arc.scene.style.*;
import arc.scene.ui.layout.*;
import arc.util.*;

public class TableOracle{
    static String f(float v){ return Float.toString(v); }

    static Spacer sp(float w, float h){
        return new Spacer(() -> w, () -> h);
    }

    static void dump(String label, Table t){
        t.validate();
        System.out.println(label + " table " + f(t.getWidth()) + "x" + f(t.getHeight()) + " min " + f(t.getMinWidth()) + "x" + f(t.getMinHeight()) + " pref " + f(t.getPrefWidth()) + "x" + f(t.getPrefHeight()) + " rows " + t.getRows() + " cols " + t.getColumns());
        int i = 0;
        for(Cell c : t.getCells()){
            Element e = c.get();
            System.out.println("  cell" + (i++) + " " + (e == null ? "empty" : f(e.x) + "," + f(e.y) + " " + f(e.getWidth()) + "x" + f(e.getHeight())) + " end=" + c.isEndRow());
        }
    }

    public static void main(String[] args){
        Core.app = new MockApplication(){
            @Override
            public ApplicationType getType(){
                return ApplicationType.desktop;
            }
        };
        Core.graphics = new MockGraphics();

        Table t = new Table();
        t.add(sp(30, 20)).pad(5);
        t.add(sp(10, 10)).expandX().fillX();
        t.row();
        t.add(sp(50, 5)).colspan(2).left();
        t.row();
        t.add(sp(15, 15)).uniform();
        t.add(sp(25, 5)).uniform().growY();
        t.setSize(200, 150);
        dump("basic", t);
        t.setSize(40, 30);
        dump("small", t);

        Table m = new Table();
        BaseDrawable bg = new BaseDrawable();
        bg.setLeftWidth(3);
        bg.setRightWidth(4);
        bg.setTopHeight(5);
        bg.setBottomHeight(6);
        bg.setMinWidth(120);
        bg.setMinHeight(10);
        m.background(bg);
        m.add(sp(20, 20)).size(33, 11).bottom().right();
        m.add(sp(7, 9)).minWidth(40).maxHeight(4);
        m.add().growX();
        m.row();
        m.add(sp(1, 1)).colspan(3).fill(0.5f, 1f).expandY();
        m.setSize(300, 100);
        m.align(Align.bottomRight);
        dump("margin", m);
        m.marginLeft(10).marginTop(2);
        m.invalidate();
        dump("margin2", m);
        m.setRound(false);
        m.align(Align.center);
        m.setSize(301, 101);
        dump("noround", m);
        System.out.println("row at 20 " + m.getRow(20) + " at 80 " + m.getRow(80));

        Table n = new Table();
        n.defaults().pad(2).left();
        Table inner = new Table();
        inner.add(sp(10, 10)).pad(1);
        inner.add(sp(12, 3));
        n.add(inner).growX();
        n.add(sp(5, 50)).colspan(1);
        n.row();
        n.add(sp(70, 3)).colspan(2).expandX();
        n.pack();
        dump("nested", n);
        dump("inner", inner);

        Table u = new Table();
        for(int i = 0; i < 7; i++){
            u.add(sp(i * 3 + 1, 10 - i)).uniformX().fillX();
            if(i % 3 == 2) u.row();
        }
        u.setSize(90, 70);
        dump("uniform", u);
        u.clearChildren();
        dump("cleared", u);
        u.add(sp(4, 4));
        u.reset();
        u.add(sp(6, 6)).padLeft(3);
        u.setSize(20, 20);
        dump("reset", u);
    }
}

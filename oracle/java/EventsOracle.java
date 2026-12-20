import arc.*;
import arc.func.*;

public class EventsOracle{
    enum Trigger{ a, b, c }

    static class Ev{
        int v;
        Ev(int v){ this.v = v; }
    }

    static class Ev2{}

    public static void main(String[] args){
        Events.on(Ev.class, e -> System.out.println("l1 " + e.v));
        Cons<Ev> l2 = e -> {
            System.out.println("l2 " + e.v);
            Events.on(Ev.class, x -> System.out.println("added " + x.v));
        };
        Events.on(Ev.class, l2);
        Events.run(Ev.class, () -> System.out.println("run-class"));
        Events.run(Trigger.a, () -> System.out.println("ta1"));
        Events.run(Trigger.b, () -> System.out.println("tb1"));
        Events.run(Trigger.a, () -> System.out.println("ta2"));
        Events.on(Trigger.class, t -> System.out.println("class-trigger " + t));
        Events.on(Ev2.class, e -> {
            System.out.println("ev2");
            Events.fire(Trigger.b);
            Events.fire(new Ev(-1));
        });

        Events.fire(new Ev(1));
        System.out.println("--");
        Events.fire(new Ev(2));
        System.out.println("--");
        System.out.println("remove " + Events.remove(Ev.class, l2) + " " + Events.remove(Ev.class, l2) + " " + Events.remove((Class)Ev2.class, (Cons)l2));
        Events.fire(new Ev(3));
        System.out.println("--");
        Events.fire(Trigger.a);
        Events.fire(Trigger.c);
        Events.fire(Trigger.b);
        System.out.println("--");
        Events.fire(new Ev2());
        System.out.println("--");
        Events.fire(Ev.class, new Ev(4));
        Events.clear();
        Events.fire(new Ev(5));
        Events.fire(Trigger.a);
        System.out.println("end");
    }
}

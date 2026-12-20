import arc.struct.*;
import arc.math.*;

public class QueueOracle{
    static void p(String s){ System.out.println(s); }

    public static void main(String[] args){
        Queue<Integer> q = new Queue<>(4);
        IntQueue iq = new IntQueue(4);
        Rand r = new Rand(99);
        StringBuilder log = new StringBuilder("ops");
        for(int step = 0; step < 400; step++){
            int op = r.random(5);
            int v = r.random(1000);
            if(op <= 1){ q.addLast(v); iq.addLast(v); }
            else if(op == 2){ q.addFirst(v); iq.addFirst(v); }
            else if(op == 3 && q.size > 0){ log.append(' ').append(q.removeFirst()).append('/').append(iq.removeLast()); }
            else if(op == 4 && q.size > 0){ int idx = r.random(q.size - 1); log.append(' ').append(q.removeIndex(idx)).append(':').append(iq.removeIndex(Math.min(idx, iq.size - 1))); }
            else if(op == 5 && q.size > 0){ log.append(' ').append(q.removeLast()); }
            if(step % 50 == 0) p("q " + step + " " + q + " " + q.hashCode() + " " + iq);
        }
        p(log.toString());
        p("final " + q + " " + iq + " " + q.indexOf(5, false) + " " + iq.indexOf(iq.size > 2 ? iq.get(2) : 0));

        PQueue<Integer> pq = new PQueue<>(3, (a, b) -> Integer.compare(a % 10, b % 10));
        for(int i = 0; i < 60; i++) pq.add(r.random(500));
        StringBuilder ps = new StringBuilder("pq");
        while(!pq.empty()) ps.append(' ').append(pq.poll());
        p(ps.toString());

        DelayedRemovalSeq<Integer> ds = new DelayedRemovalSeq<>();
        for(int i = 0; i < 20; i++) ds.add(i);
        ds.begin();
        ds.remove(3); ds.remove(Integer.valueOf(7), false); ds.remove(15); ds.removeRange(10, 12); ds.remove(3);
        ds.end();
        p("delayed " + ds);
        ds.begin(); ds.clear(); ds.end();
        p("delayed2 " + ds);

        ArrayMap<String, Integer> am = new ArrayMap<>(false, 4);
        for(int i = 0; i < 12; i++) am.put("k" + (i % 9), i);
        am.removeIndex(2); am.insert(1, "ins", 100); am.removeKey("k5");
        p("arraymap " + am + " " + am.hashCode());
    }
}

import mindustry.ai.*;

/** PathfindQueue: insertion order of tied weights, growth, peek/poll on empty. */
public class PathfindQueueOracle{
    public static void main(String[] args){
        PathfindQueue q = new PathfindQueue();
        System.out.println("empty " + q.empty() + " peek " + q.peek() + " poll " + q.poll() + " cap " + q.queue.length);
        long seed = 12345;
        StringBuilder in = new StringBuilder("in:");
        for(int i = 0; i < 200; i++){
            seed = (seed * 6364136223846793005L + 1442695040888963407L);
            // few distinct weights: many ties
            float w = ((seed >>> 33) % 17) * 0.5f;
            q.add(i, w);
            if(i % 37 == 0) in.append(' ').append(q.queue.length);
        }
        System.out.println(in + " size " + q.size + " cap " + q.queue.length + " peek " + q.peek());
        StringBuilder out = new StringBuilder("out:");
        int n = 0;
        while(!q.empty()){
            int e = q.queue[0];
            float w = q.weights[0];
            int p = q.poll();
            if(p != e) throw new RuntimeException();
            out.append(' ').append(p).append('@').append(w);
            if(++n == 60){ out.append(" ..."); }
            if(n == 100){
                q.add(1000, 3.5f); q.add(1001, 3.5f); q.add(1002, 0f);
            }
        }
        System.out.println(out);
        q.clear();
        System.out.println("cleared " + q.size + " " + q.empty() + " " + q.poll());
    }
}

import arc.math.Rand;

public class RandOracle{
    public static void main(String[] args){
        long[] seeds = {0, 1, 1234, -99999999999L, Long.MAX_VALUE};
        for(long s : seeds){
            Rand r = new Rand(s);
            System.out.println("seed " + s + " " + r.seed0 + " " + r.seed1);
            for(int i = 0; i < 5; i++) System.out.println("long " + r.nextLong());
            for(int i = 0; i < 5; i++) System.out.println("int " + r.nextInt());
            for(int i = 0; i < 5; i++) System.out.println("intn " + r.nextInt(1000));
            for(int i = 0; i < 5; i++) System.out.println("float " + Float.floatToIntBits(r.nextFloat()));
            for(int i = 0; i < 5; i++) System.out.println("double " + Double.doubleToLongBits(r.nextDouble()));
            for(int i = 0; i < 5; i++) System.out.println("bool " + r.nextBoolean());
            for(int i = 0; i < 5; i++) System.out.println("gauss " + Double.doubleToLongBits(r.nextGaussian()));
            for(int i = 0; i < 5; i++) System.out.println("range " + Float.floatToIntBits(r.range(3.5f)) + " " + r.range(7) + " " + r.random(2, 9) + " " + r.random(5));
            byte[] b = new byte[11];
            r.nextBytes(b);
            StringBuilder sb = new StringBuilder("bytes");
            for(byte x : b) sb.append(' ').append(x);
            System.out.println(sb);
        }
    }
}

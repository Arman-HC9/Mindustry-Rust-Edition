import java.util.*;
import java.lang.reflect.*;
import arc.util.noise.*;

public class NoiseOracle{
    static long h = 1125899906842597L;
    // canonical NaN: the sign of a NaN from Math.pow depends on the JVM (intrinsic or not), StrictMath gives -NaN
    static void mix(double d){ h = 31 * h + Double.doubleToLongBits(d); }
    static void mix(float f){ h = 31 * h + Float.floatToIntBits(f); }

    static double tiledStrict(double x, double y, double x1, double y1, double w, double h, double scl){
        x /= scl; y /= scl; w /= scl; h /= scl;
        double x2 = x1 + w, y2 = y1 + h;
        double s = x / w, t = y / h;
        double dx = x2 - x1, dy = y2 - y1;
        float PI = arc.math.Mathf.PI, PI2 = arc.math.Mathf.PI2;
        double nx = x1 + StrictMath.cos(s*2*PI)*dx/PI2;
        double ny = y1 + StrictMath.cos(t*2*PI)*dy/PI2;
        double nz = x1 + StrictMath.sin(s*2*PI)*dx/PI2;
        double nw = y1 + StrictMath.sin(t*2*PI)*dy/PI2;
        return Simplex.raw4d(nx, ny, nz, nw);
    }

    public static void main(String[] args) throws Exception{
        Random r = new Random(-42);
        StringBuilder sb = new StringBuilder();
        sb.append(r.nextInt()).append(' ').append(r.nextInt(100)).append(' ').append(r.nextInt(64)).append(' ').append(r.nextInt(1000000007)).append(' ')
          .append(r.nextLong()).append(' ').append(r.nextDouble()).append(' ').append(r.nextFloat()).append(' ').append(r.nextBoolean()).append(' ').append(r.nextGaussian()).append(' ').append(r.nextGaussian());
        byte[] bytes = new byte[7]; r.nextBytes(bytes);
        for(byte b : bytes) sb.append(' ').append(b);
        System.out.println("random " + sb);

        Method raw3 = Noise.class.getDeclaredMethod("rawNoise", double.class, double.class, double.class);
        raw3.setAccessible(true);
        for(int pass = 0; pass < 2; pass++){
            if(pass == 1) Noise.setSeed(12345);
            h = 1125899906842597L;
            for(int i = 0; i < 400; i++){
                double x = (i * 7.31) - 1200.5, y = (i * -3.17) + 41.25, z = i * 0.913 - 77;
                mix(Noise.rawNoise(x / 10));
                mix(Noise.rawNoise(x / 13, y / 9));
                mix((double)raw3.invoke(null, x / 11, y / 7, z / 5));
                mix(Noise.snoise((float)x, (float)y, 30f, 2f));
                mix(Noise.nnoise((float)x, (float)y, 20f, 1.5f));
                mix(Noise.noise((float)x, (float)y, 40f, 3f, 1.7f));
                mix(Noise.snoise3((float)x, (float)y, (float)z, 25f, 1f));
            }
            System.out.println("noise" + pass + " " + h);
        }

        h = 1125899906842597L;
        for(int i = 0; i < 400; i++){
            double x = (i * 7.31) - 1200.5, y = (i * -3.17) + 41.25, z = i * 0.913 - 77, w = i * 1.7 - 300;
            mix(Simplex.raw2d(i * 31, x / 17, y / 13));
            mix(Simplex.raw3d(-i, x / 17, y / 13, z / 11));
            mix(Simplex.raw4d(x / 17, y / 13, z / 11, w / 7));
            mix(Simplex.noise2d(i, 3.5, 0.6, 1 / 40.0, x, y));
            mix(Simplex.noise3d(i, 4, 0.5, 1 / 60.0, x, y, z));
            mix(Simplex.noise4d(2, 0.5, 1 / 30.0, x, y, z, w));
            // rawTiled with StrictMath (HotSpot's Math.sin/cos intrinsics may differ by 1 ulp from fdlibm)
            mix(tiledStrict(x, y, 3, 4, 200, 150, 30));
        }
        System.out.println("simplex " + h);

        h = 1125899906842597L;
        for(int i = 0; i < 400; i++){
            double x = (i * 7.31) - 1200.5, y = (i * -3.17) + 41.25, z = i * 0.913 - 77;
            mix(Ridged.noise2d(i, x, y, 1 / 50.0));
            mix(Ridged.noise2d(i * 3 + Integer.MAX_VALUE - 200, x, y, 4, 1 / 70.0));
            mix(Ridged.noise2d(-i, x * 1e7, y * 3e8, 3, 0.7, 1 / 20.0));
            mix(Ridged.noise3d(i, x, y, z, 1 / 50f));
            mix(Ridged.noise3d(i, x, y, z, 5, 1 / 33f));
        }
        System.out.println("ridged " + h);

        h = 1125899906842597L;
        VoronoiNoise v = new VoronoiNoise(987654321L, false);
        VoronoiNoise vm = new VoronoiNoise(-5L, true);
        vm.setUseDistance(true);
        for(int i = 0; i < 300; i++){
            double x = (i * 7.31) - 1200.5, y = (i * -3.17) + 41.25, z = i * 0.913 - 77;
            mix(v.noise(x, y, 1 / 20.0));
            mix(v.noise(x, y, z, 1 / 25.0));
            mix(vm.noise(x, y, 1 / 20.0));
            mix(vm.noise(x, y, z, 1 / 25.0));
            v.setUseDistance(i % 2 == 0);
        }
        System.out.println("voronoi " + h);
    }
}

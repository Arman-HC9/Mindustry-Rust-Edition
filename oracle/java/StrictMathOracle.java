import java.util.*;

public class StrictMathOracle{
    public static void main(String[] a){
        Random r = new Random(7);
        int n = 20000;
        double[] in = new double[n], in2 = new double[n];
        for(int i = 0; i < n; i++){
            int kind = i % 5;
            double v = switch(kind){
                case 0 -> (r.nextDouble() - 0.5) * 20;
                case 1 -> (r.nextDouble() - 0.5) * 2000;
                case 2 -> (r.nextDouble() - 0.5) * 1e9;
                case 3 -> (r.nextDouble() - 0.5) * 1e-3;
                default -> Double.longBitsToDouble(r.nextLong());
            };
            in[i] = v;
            in2[i] = (r.nextDouble() - 0.5) * 50;
        }
        String[] names = {"sin", "cos", "tan", "asin", "acos", "atan", "atan2", "exp", "log", "log10", "pow", "sqrt", "cbrt", "sinh", "cosh", "tanh", "expm1", "log1p", "hypot"};
        long[] hash = new long[names.length];
        for(int i = 0; i < n; i++){
            double x = in[i], y = in2[i];
            double ax = Math.abs(x);
            double[] res = {StrictMath.sin(x), StrictMath.cos(x), StrictMath.tan(x), StrictMath.asin(x / 1e9), StrictMath.acos(x / 1e9), StrictMath.atan(x),
                StrictMath.atan2(x, y), StrictMath.exp(y * 10), StrictMath.log(ax), StrictMath.log10(ax), StrictMath.pow(ax, y), StrictMath.sqrt(ax), StrictMath.cbrt(x),
                StrictMath.sinh(y), StrictMath.cosh(y), StrictMath.tanh(y), StrictMath.expm1(y), StrictMath.log1p(ax), StrictMath.hypot(x, y)};
            for(int k = 0; k < res.length; k++) hash[k] = hash[k] * 31 + Double.doubleToLongBits(res[k]);
        }
        for(int k = 0; k < names.length; k++) System.out.println(names[k] + " " + hash[k]);
    }
}

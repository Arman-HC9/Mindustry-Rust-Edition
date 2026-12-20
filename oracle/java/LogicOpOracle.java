import mindustry.logic.*;

import java.lang.reflect.*;

/** LogicOp: every non-random operation on a grid of operands (function1/function2 via reflection), and
 * ConditionOp.function. Doubles printed exactly (raw bits in hex). */
public class LogicOpOracle{
    public static void main(String[] args) throws Exception{
        double[] vals = {0, -0.0, 1, -1, 2.5, -2.5, 3, 7, -7, 0.1, 1e-7, 45, 90, 180, 360, 1e10, -1e10, 64, 65, 1e19, -1e19,
            Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 0.5, -0.5, 1.5, 123456789.987, Math.PI};
        Field f1 = LogicOp.class.getDeclaredField("function1"), f2 = LogicOp.class.getDeclaredField("function2");
        f1.setAccessible(true); f2.setAccessible(true);
        Method g1 = null, g2 = null;
        for(LogicOp op : LogicOp.all){
            if(op == LogicOp.rand) continue;
            System.out.println("# " + op.name() + " " + op + " unary=" + op.unary + " func=" + op.func + " obj=" + (op.objFunction2 != null));
            Object fn = op.unary ? f1.get(op) : f2.get(op);
            Method m = null;
            for(Method x : fn.getClass().getMethods()) if(x.getName().equals("get")){ m = x; m.setAccessible(true); }
            for(double a : vals){
                if(op.unary){
                    double r = (double)m.invoke(fn, a);
                    System.out.println(Double.isNaN(r) ? "nan" : Long.toHexString(Double.doubleToRawLongBits(r)));
                }else{
                    StringBuilder sb = new StringBuilder();
                    for(double b : vals){
                        double r = (double)m.invoke(fn, a, b);
                        sb.append(Double.isNaN(r) ? "nan" : Long.toHexString(Double.doubleToRawLongBits(r))).append(' ');
                    }
                    System.out.println(sb.toString().trim());
                }
            }
        }
        Field cf = ConditionOp.class.getDeclaredField("function");
        cf.setAccessible(true);
        for(ConditionOp op : ConditionOp.all){
            Object fn = cf.get(op);
            Method m = null;
            for(Method x : fn.getClass().getMethods()) if(x.getName().equals("get")){ m = x; m.setAccessible(true); }
            StringBuilder sb = new StringBuilder("# cond " + op.name() + " " + op + " ");
            for(double a : vals) for(double b : vals) sb.append((boolean)m.invoke(fn, a, b) ? '1' : '0');
            System.out.println(sb);
        }
    }
}

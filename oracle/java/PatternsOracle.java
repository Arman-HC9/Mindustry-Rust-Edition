import arc.math.*;
import mindustry.entities.pattern.*;

/** The shoot patterns: offsets, rotations and delays of their shots, before and after flip(). */
public class PatternsOracle{
    static void run(String name, ShootPattern p){
        for(int total = 0; total < 4; total++){
            StringBuilder sb = new StringBuilder(name + " " + total + ":");
            int[] barrel = {0};
            p.shoot(total, (x, y, rot, delay, mover) -> sb.append(" ").append(x).append(",").append(y).append(",").append(rot).append(",").append(delay).append(mover == null ? "" : "m"), () -> barrel[0]++);
            System.out.println(sb + " b=" + barrel[0]);
        }
    }

    public static void main(String[] args){
        Mathf.rand.setSeed(7);
        ShootPattern[] ps = {
            new ShootPattern(){{ shots = 3; shotDelay = 2f; firstShotDelay = 1f; }},
            new ShootAlternate(7f){{ shots = 3; barrels = 3; barrelOffset = 1; }},
            new ShootBarrel(){{ barrels = new float[]{1f, 2f, 3f, -4f, 5f, -6f}; shots = 3; shotDelay = 4f; }},
            new ShootHelix(3f, 2f){{ shots = 2; }},
            new ShootMulti(new ShootAlternate(3f), new ShootSpread(3, 10f), new ShootHelix()),
            new ShootSine(){{ shots = 5; }},
            new ShootSpread(4, 15f){{ shotDelay = 1.5f; }},
            ShootSpread.circle(6),
            new ShootSummon(1f, 2f, 30f, 10f){{ shots = 3; }},
        };
        for(int i = 0; i < ps.length; i++){
            run("p" + i, ps[i]);
            ShootPattern c = ps[i].copy();
            c.flip();
            run("p" + i + "f", c);
            run("p" + i + "o", ps[i]);
        }
    }
}

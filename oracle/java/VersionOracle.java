import mindustry.core.*;

/** Version.isAtLeast(build, revision, str). */
public class VersionOracle{
    public static void main(String[] args){
        String[] strs = {null, "", "120", "120.1", "146.0", "146", "146.2", "abc", "146.x", ".5", "7.", "160.8", "161"};
        int[][] vs = {{0, 0}, {-1, 0}, {120, 0}, {120, 1}, {146, 0}, {146, 1}, {146, 3}, {160, 8}, {161, 0}};
        for(int[] v : vs){
            for(String s : strs){
                System.out.println(v[0] + " " + v[1] + " " + s + " " + Version.isAtLeast(v[0], v[1], s));
            }
        }
    }
}

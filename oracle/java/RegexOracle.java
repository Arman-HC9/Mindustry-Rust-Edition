import java.util.*;
import java.util.regex.*;

/** java.util.regex + String.split/replaceAll/matches, compared with rt::jregex. */
public class RegexOracle{
    static void split(String s, String regex, int limit){
        System.out.println("split " + s + " / " + regex + " / " + limit + " = [" + String.join("|", s.split(regex, limit)) + "] " + s.split(regex, limit).length);
    }

    public static void main(String[] args){
        split("a,b,,c,,", ",", 0);
        split("a,b,,c,,", ",", -1);
        split("boo:and:foo", "o", 0);
        split("boo:and:foo", "o", 2);
        split("boo:and:foo", "o", -2);
        split("abc", "", 0);
        split(" a  b ", "\\s+", 0);
        split("a:b:c", ":", 2);
        split("", ",", 0);
        split(",a", ",", 0);
        split("x1y22z", "\\d*", 0);
        split("key = value = v2", "\\s*=\\s*", 2);

        System.out.println(("hello.world.png").replaceAll("(.*)\\..*", "$1"));
        System.out.println(("x1y22").replaceAll("\\d+", "<$0>"));
        System.out.println(("cost: 5 and 7").replaceAll("(\\d)", "\\$$1"));
        System.out.println(("aaa").replaceFirst("a", "b"));
        System.out.println(("abc").replaceAll("", "-"));
        System.out.println(("a1b2").replaceAll("([a-z])(\\d)", "$2$1$10"));

        System.out.println(Pattern.quote("a.b") + " " + "a.b".matches(Pattern.quote("a.b")) + " " + "axb".matches(Pattern.quote("a.b")));
        System.out.println(Pattern.quote("x\\Ey") + " " + "x\\Ey".matches(Pattern.quote("x\\Ey")));
        System.out.println("file.PnG".matches("(?i).*" + Pattern.quote(".png")) + " " + "file.jpg".matches("(?i).*" + Pattern.quote(".png")));
        System.out.println("pack.json".matches("pack\\.json") + " " + "pack.jsonx".matches("pack\\.json"));
        System.out.println("abcXYZ".matches("\\p{Alpha}+") + " " + "ab1".matches("\\p{Alpha}+") + " " + "a b".matches("\\p{Lower}\\p{Space}\\p{Lower}"));

        Matcher m = Pattern.compile("(.*?)(\\d+)$").matcher("frame12");
        System.out.println(m.matches() + " " + m.group(1) + " " + m.group(2) + " " + m.groupCount());
        m = Pattern.compile("(.*?)(\\d+)$").matcher("frame");
        System.out.println(m.matches());
        m = Pattern.compile("\\d+").matcher("a1b22c333");
        StringBuilder b = new StringBuilder();
        while(m.find()) b.append(m.group()).append('@').append(m.start()).append('-').append(m.end()).append(' ');
        System.out.println(b);
        m = Pattern.compile("(a)?b").matcher("b");
        System.out.println(m.matches() + " " + m.group(1));
        m = Pattern.compile("ab").matcher("abc");
        System.out.println(m.lookingAt() + " " + m.matches());
    }
}

import java.nio.file.*;
import java.util.*;

/** Writes `Locale.getDisplayName(Locale)` of the languages of the game, in each of these languages:
 * `java oracle/java/LocaleNames.java resources/locales arc/arc-core/src/rt/locale_names.txt`. */
public class LocaleNames{
    static Locale of(String s){
        String[] p = s.split("_");
        return p.length > 1 ? new Locale(p[0], p[1]) : new Locale(p[0]);
    }

    public static void main(String[] args) throws Exception{
        List<String> all = new ArrayList<>(Arrays.asList(Files.readString(Path.of(args[0])).trim().split("\\s+")));
        StringBuilder out = new StringBuilder("#");
        for(String l : all) out.append('\t').append(of(l));
        out.append('\n');
        for(String ui : all){
            out.append(of(ui));
            for(String l : all) out.append('\t').append(of(l).getDisplayName(of(ui)));
            out.append('\n');
        }
        Files.writeString(Path.of(args[1]), out.toString());
    }
}

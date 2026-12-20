import arc.files.*;
import arc.struct.*;
import arc.util.*;

import java.util.*;

/** Run from mindustry-rs/ (fixtures in oracle/data/i18n). */
public class I18NOracle{
    static void p(String s){ System.out.println(s); }

    static String chain(I18NBundle b){
        StringBuilder sb = new StringBuilder();
        for(I18NBundle c = b; c != null; c = c.getParent()) sb.append('[').append(c.getLocale()).append(']');
        return sb.toString();
    }

    static void dump(String name, I18NBundle b){
        p(name + " locale=" + b.getLocale() + " chain=" + chain(b));
        String[] keys = {"greet", "count", "pct", "only.base", "only.fr", "only.ca", "only.en", "quote", "unicode", "multi", "missing", "float", "int"};
        for(String k : keys){
            p(name + " " + k + " has=" + b.has(k) + " get=" + b.get(k) + " or=" + b.get(k, "DEF") + " null=" + b.getOrNull(k));
        }
        try{
            p(name + " fmt " + b.format("greet", "Ana") + " | " + b.format("count", 3, 12345.678) + " | " + b.format("quote", "x") + " | " + b.format("float", 1.5f) + " | " + b.format("int", 2.5) + " | " + b.format("int", 3.5) + " | " + b.format("count", -7L, 1e7));
        }catch(IllegalArgumentException e){
            p(name + " fmt error " + e.getMessage());
        }
        //percent: rt::message_format uses the root "%" suffix for every locale (CLDR per-locale percent patterns not ported)
        if(b.getLocale().getLanguage().isEmpty() || b.getLocale().getLanguage().equals("en")) p(name + " pct " + b.format("pct", 0.256));
        p(name + " ffloat " + b.formatFloat("float", 3.14159f, 2) + " | " + b.formatFloat("float", 2f, 0) + " | " + b.formatString("{0}-{1}", "a", 1234567));
        try{
            p(name + " notnull " + b.getNotNull("missing"));
        }catch(MissingResourceException e){
            p(name + " notnull error " + e.getMessage());
        }
    }

    public static void main(String[] args){
        Fi base = new Fi("oracle/data/i18n/bundle");
        Locale[] locales = {Locale.ROOT, new Locale("fr"), new Locale("fr", "CA"), new Locale("fr", "BE"), new Locale("de", "DE", "POSIX"), new Locale("de", "AT"), new Locale("in"), new Locale("id", "ID"), new Locale("ja"), new Locale("en", "US"), new Locale("", "CA"), new Locale("es", "", "X")};
        for(Locale l : locales){
            dump("b[" + l + "]", I18NBundle.createBundle(base, l));
        }
        dump("default", I18NBundle.createBundle(base));
        I18NBundle.setSimpleFormatter(true);
        dump("simple-fr", I18NBundle.createBundle(base, new Locale("fr")));
        I18NBundle.setSimpleFormatter(false);
        I18NBundle e = I18NBundle.createEmptyBundle();
        dump("empty", e);
        try{
            I18NBundle.createBundle(new Fi("oracle/data/i18n/nothing"), new Locale("fr"));
        }catch(MissingResourceException ex){
            p("missing " + ex.getMessage());
        }
        I18NBundle d = I18NBundle.createBundle(base, new Locale("fr", "CA"));
        d.debug("XX");
        p("debug " + d.get("greet") + " " + d.get("only.fr") + " " + d.get("only.ca"));
        I18NBundle d2 = I18NBundle.createBundle(base, new Locale("de"));
        ObjectMap<String, String> props = new ObjectMap<>();
        props.put("greet", "Yo {0}");
        d2.setProperties(props);
        p("setprops " + d2.format("greet", "Bo") + " " + d2.get("count"));
        StringBuilder keys = new StringBuilder("keys");
        for(String k : I18NBundle.createBundle(base, Locale.ROOT).getKeys()) keys.append(' ').append(k);
        p(keys.toString());
    }
}

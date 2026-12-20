import java.text.*;
import java.util.*;
import arc.util.*;

public class LocaleOracle{
    public static void main(String[] args) throws Exception{
        String[] tags = {"", "en", "be", "bg", "ca", "cs", "da", "de", "es", "et", "eu", "fil", "fi", "fr", "hu", "id_ID", "it", "ja", "ko", "lt", "nl_BE", "nl", "pl", "pt_BR", "pt_PT", "ro", "ru", "sr", "sv", "th", "tk", "tr", "uk_UA", "vi", "zh_CN", "zh_TW", "in_ID", "de_CH", "hi", "ar", "fa", "he", "nb", "el", "sk", "hr"};
        Object[] values = {0, 7, -7, 1234, -1234567, 1234567890123L, 0.5f, 0.1f, 2.0625, 1.0005, 0.0625, -0.0001, -0.0, 1e20, 123456.7891, Double.NaN, Double.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY, (short)300, (byte)-5, "str", null};
        for(String tag : tags){
            String[] p = tag.split("_");
            Locale l = p.length == 1 ? new Locale(p[0]) : new Locale(p[0], p[1]);
            DecimalFormatSymbols s = DecimalFormatSymbols.getInstance(l);
            DecimalFormat nf = (DecimalFormat)NumberFormat.getInstance(l);
            System.out.println("locale [" + tag + "] dec=" + (int)s.getDecimalSeparator() + " grp=" + (int)s.getGroupingSeparator() + " minus=" + (int)s.getMinusSign() + " zero=" + (int)s.getZeroDigit() + " inf=" + s.getInfinity() + " nan=" + s.getNaN() + " pattern=" + nf.toPattern() + " neg=" + nf.getNegativePrefix() + "|" + nf.getNegativeSuffix());
            TextFormatter tf = new TextFormatter(l, true);
            StringBuilder b = new StringBuilder();
            for(Object v : values) b.append(tf.format("{0}", v)).append(" ; ");
            System.out.println("fmt [" + tag + "] " + b);
        }
        TextFormatter tf = new TextFormatter(Locale.ROOT, true);
        String[] patterns = {"a {0} b {1} c", "it's {0}", "{{0}} {{{0}}} {{{{", "'{0}' '' x", "{2} {0}", "{ 0 }", "no args", "{1}{0}{1}", "brace } alone", "{0,number}", "{0,number,integer}", "{0,number,percent}"};
        for(String pat : patterns){
            try{
                System.out.println("mf [" + pat + "] -> [" + tf.format(pat, 3.75, "x") + "]");
            }catch(Exception e){
                System.out.println("mf [" + pat + "] -> " + e);
            }
        }
        TextFormatter sf = new TextFormatter(Locale.ROOT, false);
        String[] spatterns = {"a {0} b {1} c", "it's {0}", "{{0}} {{{0}}}", "no args", "{1}{0}", "{", "{}", "{a}", "{5}"};
        for(String pat : spatterns){
            try{
                System.out.println("sf [" + pat + "] -> [" + sf.format(pat, 3.75, null) + "]");
            }catch(Exception e){
                System.out.println("sf [" + pat + "] -> " + e);
            }
        }
    }
}

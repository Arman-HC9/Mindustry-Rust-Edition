import arc.util.*;
import arc.util.CommandHandler.*;

public class CommandOracle{
    static void p(String s){ System.out.println(s); }
    static String last = "";

    public static void main(String[] args){
        String[] specs = {"", "<a>", "<a> <b>", "<a> [b]", "[a] [b]", "<a> [b...]", "<a...>", "[a...]", "<a> <b> [c] [d...]", "<a>  <b>", "<a> ", " ",
            "<a", "ab", "<>", "[a] <b>", "<a...> <b>", "x<a>", "<é>", "<ab]"};
        CommandHandler handler = new CommandHandler("/");
        for(int i = 0; i < specs.length; i++){
            String name = "c" + i;
            try{
                Command c = handler.<String>register(name, specs[i], "desc " + i, (a, param) -> last = name + "|" + String.join("|", a) + "#" + a.length + "@" + param);
                StringBuilder sb = new StringBuilder("reg " + name + " '" + c.paramText + "' " + c.params.length);
                for(CommandParam cp : c.params) sb.append(' ').append(cp.name).append(':').append(cp.optional).append(':').append(cp.variadic);
                p(sb.toString());
            }catch(IllegalArgumentException e){
                p("reg " + name + " error " + e.getMessage());
            }
        }
        handler.register("plain", "plain desc", a -> last = "plain#" + a.length);
        handler.register("c1", "<x> <y>", "override", a -> last = "c1 override " + String.join(",", a));
        StringBuilder order = new StringBuilder("order");
        for(Command c : handler.getCommandList()) order.append(' ').append(c.text);
        p(order.toString());
        handler.removeCommand("c3");
        handler.removeCommand("nope");

        String[] rest = {"", "a", "a b", "a b c", "a  b", "a b ", " a", "a b c d e", "hello world  spaced  ", "é ü"};
        String[] cmds = {"c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11", "plain", "zz"};
        for(String cmd : cmds){
            for(String r : rest){
                String msg = "/" + cmd + (r.isEmpty() ? "" : " " + r);
                last = "-";
                CommandResponse res = handler.handleMessage(msg, "P");
                p("msg '" + msg + "' " + res.type + " " + (res.command == null ? "null" : res.command.text) + " " + res.runCommand + " " + last);
            }
        }
        String[] odd = {"c0", "/", "", "//c0", "/c0 ", "/ c0", "/plain x"};
        for(String o : odd){
            last = "-";
            CommandResponse res = handler.handleMessage(o);
            p("odd '" + o + "' " + res.type + " " + res.runCommand + " " + last);
        }
        CommandResponse nul = handler.handleMessage(null);
        p("null " + nul.type + " " + nul.runCommand);
        handler.setPrefix("!!");
        p("prefix " + handler.getPrefix() + " " + handler.handleMessage("!!c2 x y").type + " " + last + " " + handler.handleMessage("/c2 x y").type);

        //PerformanceCounter formatting
        PerformanceCounters counters = new PerformanceCounters();
        float[] currents = {0.0123f, 1.5f, 0.000001f, 2147.5f, 0.25f};
        float[] deltas = {0.016f, 2f, 0f, 0.5f, 1f};
        for(int i = 0; i < currents.length; i++){
            PerformanceCounter c = i % 2 == 0 ? counters.add("counter" + i) : counters.add("w" + i, 3);
            for(int k = 0; k < 4; k++){
                c.current = currents[i] * (k + 1);
                c.valid = true;
                c.tick(deltas[(i + k) % deltas.length]);
            }
            p("pc " + c + " | " + Float.floatToIntBits(c.time.value) + " " + Float.floatToIntBits(c.load.value) + " " + Float.floatToIntBits(c.load.latest));
        }
        p("pcs " + counters.toString().replace('\n', '/'));
    }
}

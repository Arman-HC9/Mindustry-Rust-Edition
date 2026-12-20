import mindustry.*;
import mindustry.logic.*;
import mindustry.logic.LExecutor.*;

/** LAssembler/LParser/LExecutor: assembles small logic programs (no content needed) and prints the text buffer and
 * every variable after running; also the round trip `LAssembler.write(LAssembler.read(...))`. */
public class LogicScriptOracle{
    static String[] programs = {
        "set a 1\nset b 2\nop add c a b\nop mul d c 2.5\nprint d\nprint \"x\"\nprint c",
        "set i 0\nloop:\nop add i i 1\njump loop lessThan i 10\nprint i\nend\nprint 99",
        "set x 7\nop mod y x 3\nop pow z 2 10\nop idiv w 17 5\nop shl s 1 40\nop not n 5\nop atan2 q 3 4\nop dst r 3 4\nop max m 3 9\nop abs ab -4.5\nop floor f 2.7\nop round rr 2.5\nop sqrt sq 2\nop sin sn 30\nop strictEqual se x 7",
        "set a 0x1f\nset b 0b101\nset c -0xff\nset d %ff0000\nset e %[red]\nset f 1e3\nset g 1.5e-2\nset h 5ab\nset i 999999999999999999999\nset j .5\nset k +3",
        "print \"a\\nb\\\"c\\\\d\"\nprint \"{0} and {1}\"\nformat 5\nformat \"abc\"\nformat 2.5\nprint \"tail\"",
        "set t \"hello\"\nread c t 1\nread d t 99\nsensor n t @size\nset a 1\nset b null\nselect r equal a 1 10 20\nselect s lessThan a 0 10 20\nop equal e b null",
        "packcolor c 1 0.5 0 1\nunpackcolor r g b a c",
        "wait 0\nset a 1\nwait 0.1\nset b 2\nstop\nset c 3",
        "jump 3 always x false\nset a 1\nset b 2\nset c 3\njump nowhere always\nset d 4",
        "set a 1 # comment\n; set b 2;set c 3\nunknownthing 1 2\nop add\nset \"quoted\" 5\nprint \"un",
        "set q 1\nbogus a b c",
        "op add x 1 2\njump 0 lessThan x 5\nstop",
        "set cnt 0\nstart:\nop add cnt cnt 1\nop mod m cnt 3\njump skip notEqual m 0\nprint \"fizz\"\nskip:\njump start lessThan cnt 8\nprintflush message1",
        "print 5\nset z 3",
        "set a 5\nset @counter 0\nprint a",
        "end\nubind @poly\nucontrol move 1 2\nucontrol within 1 2 3 r\nradar enemy any any distance turret1 1 result\nradar ally flying ground health turret2 0 r2\nuradar enemy any any distance 0 1 r3\nulocate building core true @copper ox oy found b\nulocate ore core true @lead ox oy found b\nbad enemy\nucontrol nonexistent 1\ngetblock block r 1 2\nsetblock floor @air 1 2\nspawn @dagger 1 2 90 @sharded r true\nfetch unit r @sharded 0 @flare\nfetch bad",
    };

    static String show(LVar v){
        if(v.isobj) return v.name + " obj " + (v.objval == null ? "null" : v.objval instanceof String s ? "\"" + s + "\"" : v.objval.toString()) + (v.constant ? " const" : "");
        return v.name + " num " + Long.toHexString(Double.doubleToRawLongBits(v.numval)) + (v.constant ? " const" : "");
    }

    public static void main(String[] args){
        Vars.logicVars = new GlobalVars();
        Vars.logicVars.put("null", null);
        Vars.logicVars.put("true", 1);
        Vars.logicVars.put("false", 0);
        Vars.logicVars.put("@pi", Math.PI);

        for(int n = 0; n < programs.length; n++){
            String code = programs[n];
            System.out.println("# program " + n);
            try{
                var read = LAssembler.read(code, false);
                System.out.println("round: " + LAssembler.write(read).replace("\n", "|"));
                LAssembler asm = LAssembler.assemble(code, false);
                LExecutor exec = new LExecutor();
                exec.load(asm);
                int steps = 0;
                while(steps++ < 300 && !exec.yield && !exec.stop && !(exec.counter.numval >= exec.instructions.length && steps > 1 && exec.counter.numval != 0)){
                    exec.runOnce();
                    if(exec.counter.numval >= exec.instructions.length) break;
                }
                System.out.println("steps " + steps + " counter " + (int)exec.counter.numval + " text " + exec.textBuffer.toString().replace("\n", "\\n"));
                for(LVar v : exec.vars) System.out.println(show(v));
            }catch(Throwable t){
                System.out.println("error " + t.getClass().getSimpleName() + ": " + t.getMessage());
            }
        }
    }
}

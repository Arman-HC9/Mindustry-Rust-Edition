//! Oracle for LAssembler/LParser/LExecutor (golden: oracle/golden/LogicScriptOracle.txt).
use mindustry::logic::global_vars::GlobalVars;
use mindustry::logic::l_assembler::LAssembler;
use mindustry::logic::l_executor::LExecutor;
use mindustry::logic::l_var::{LObj, LVar};
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/LogicScriptOracle.txt");

const PROGRAMS: &[&str] = &[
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
];

fn show(v: &LVar) -> String {
    let c = if v.constant { " const" } else { "" };
    if v.isobj {
        let o = match &v.objval {
            None => "null".to_string(),
            Some(LObj::Str(s)) => format!("\"{s}\""),
            Some(o) => o.java_to_string(),
        };
        format!("{} obj {}{}", v.name, o, c)
    } else {
        format!("{} num {:x}{}", v.name, v.numval.to_bits(), c)
    }
}

#[test]
fn oracle_logic_script() {
    Vars::set_logic_vars(GlobalVars::new());
    let lv = Vars::logic_vars();
    lv.put_full("null", mindustry::logic::global_vars::GValue::Obj(None), false, true);
    lv.put("true", 1);
    lv.put("false", 0);
    lv.put("@pi", std::f64::consts::PI);

    let mut out: Vec<String> = Vec::new();
    for (n, code) in PROGRAMS.iter().enumerate() {
        out.push(format!("# program {n}"));
        let r = std::panic::catch_unwind(|| {
            let mut out: Vec<String> = Vec::new();
            let read = LAssembler::read(code, false);
            out.push(format!("round: {}", LAssembler::write(&read).replace('\n', "|")));
            let asm = LAssembler::assemble(code, false);
            let mut exec = LExecutor::new();
            exec.load(&asm);
            let mut steps = 0;
            loop {
                let cond = steps < 300;
                steps += 1;
                let counter = exec.counter().borrow().numval;
                if !(cond && !exec.yield_ && !exec.stop && !(counter >= exec.instructions.len() as f64 && steps > 1 && counter != 0.0)) {
                    break;
                }
                exec.run_once();
                if exec.counter().borrow().numval >= exec.instructions.len() as f64 {
                    break;
                }
            }
            let text = String::from_utf16_lossy(&exec.text_buffer).replace('\n', "\\n");
            out.push(format!("steps {steps} counter {} text {text}", exec.counter().borrow().numval as i32));
            for v in &exec.vars {
                out.push(show(&v.borrow()));
            }
            out
        });
        match r {
            Ok(lines) => out.extend(lines),
            Err(e) => {
                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                out.push(format!("error {msg}"));
            }
        }
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, g) in golden.iter().enumerate() {
        assert_eq!(out.get(i).map(|s| s.as_str()), Some(*g), "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}

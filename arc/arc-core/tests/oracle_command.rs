//! Differential test against Java (golden: oracle/golden/CommandOracle.txt): CommandHandler parsing and
//! PerformanceCounter(s) formatting.
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use arc_core::rt::java::float_to_int_bits as fb;
use arc_core::util::command_handler::CommandHandler;
use arc_core::util::performance_counters::PerformanceCounters;

fn panic_msg(e: Box<dyn std::any::Any + Send>) -> String {
    let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
    s.strip_prefix("IllegalArgumentException: ").unwrap_or(&s).to_string()
}

fn run() -> Vec<String> {
    let mut out = Vec::new();
    let last = Rc::new(RefCell::new(String::new()));
    let specs = [
        "", "<a>", "<a> <b>", "<a> [b]", "[a] [b]", "<a> [b...]", "<a...>", "[a...]", "<a> <b> [c] [d...]", "<a>  <b>", "<a> ", " ", "<a", "ab",
        "<>", "[a] <b>", "<a...> <b>", "x<a>", "<é>", "<ab]",
    ];
    let mut handler: CommandHandler<String> = CommandHandler::new("/");
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (i, spec) in specs.iter().enumerate() {
        let name = format!("c{i}");
        let l = last.clone();
        let n2 = name.clone();
        let r = catch_unwind(AssertUnwindSafe(|| {
            handler.register_params(&name, spec, &format!("desc {i}"), move |a, param| {
                *l.borrow_mut() = format!("{}|{}#{}@{}", n2, a.join("|"), a.len(), param.map_or("null", |s| s.as_str()));
            })
        }));
        match r {
            Ok(c) => {
                let mut sb = format!("reg {} '{}' {}", name, c.param_text, c.params.len());
                for cp in &c.params {
                    sb += &format!(" {}:{}:{}", cp.name, cp.optional, cp.variadic);
                }
                out.push(sb);
            }
            Err(e) => out.push(format!("reg {} error {}", name, panic_msg(e))),
        }
    }
    std::panic::set_hook(prev_hook);
    let l = last.clone();
    handler.register_args("plain", "plain desc", move |a| *l.borrow_mut() = format!("plain#{}", a.len()));
    let l = last.clone();
    handler.register_params_args("c1", "<x> <y>", "override", move |a| *l.borrow_mut() = format!("c1 override {}", a.join(",")));
    let order: Vec<String> = handler.get_command_list().iter().map(|c| c.text.clone()).collect();
    out.push(format!("order {}", order.join(" ")));
    handler.remove_command("c3");
    handler.remove_command("nope");

    let rest = ["", "a", "a b", "a b c", "a  b", "a b ", " a", "a b c d e", "hello world  spaced  ", "é ü"];
    let cmds = ["c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11", "plain", "zz"];
    let p = "P".to_string();
    for cmd in cmds {
        for r in rest {
            let msg = format!("/{}{}", cmd, if r.is_empty() { String::new() } else { format!(" {r}") });
            *last.borrow_mut() = "-".into();
            let res = handler.handle_message_params(Some(&msg), Some(&p));
            out.push(format!(
                "msg '{}' {} {} {} {}",
                msg,
                res.type_,
                res.command.as_ref().map_or("null".to_string(), |c| c.text.clone()),
                res.run_command.as_deref().unwrap_or("null"),
                last.borrow()
            ));
        }
    }
    for o in ["c0", "/", "", "//c0", "/c0 ", "/ c0", "/plain x"] {
        *last.borrow_mut() = "-".into();
        let res = handler.handle_message(Some(o));
        out.push(format!("odd '{}' {} {} {}", o, res.type_, res.run_command.as_deref().unwrap_or("null"), last.borrow()));
    }
    let nul = handler.handle_message(None);
    out.push(format!("null {} {}", nul.type_, nul.run_command.as_deref().unwrap_or("null")));
    handler.set_prefix("!!");
    let t1 = handler.handle_message(Some("!!c2 x y")).type_;
    let l1 = last.borrow().clone();
    let t2 = handler.handle_message(Some("/c2 x y")).type_;
    out.push(format!("prefix {} {} {} {}", handler.get_prefix(), t1, l1, t2));

    let mut counters = PerformanceCounters::new();
    let currents = [0.0123f32, 1.5, 0.000001, 2147.5, 0.25];
    let deltas = [0.016f32, 2.0, 0.0, 0.5, 1.0];
    for i in 0..currents.len() {
        let c = if i % 2 == 0 { counters.add(&format!("counter{i}")) } else { counters.add_window(&format!("w{i}"), 3) };
        for k in 0..4 {
            c.current = currents[i] * (k + 1) as f32;
            c.valid = true;
            c.tick_delta(deltas[(i + k) % deltas.len()]);
        }
        let s = format!("pc {} | {} {} {}", c, fb(c.time.value), fb(c.load.value), fb(c.load.latest));
        out.extend(s.split('\n').map(str::to_string));
    }
    out.push(format!("pcs {}", counters.to_java_string().replace('\n', "/")));
    out
}

#[test]
fn command_matches_java() {
    let out = run();
    let golden: Vec<&str> = include_str!("../../../oracle/golden/CommandOracle.txt").lines().collect();
    let mut failures = Vec::new();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        if a != b {
            failures.push(format!("line {}:\n rust: {}\n java: {}", i + 1, a, b));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(out.len(), golden.len());
}

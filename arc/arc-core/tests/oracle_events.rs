//! Oracle for arc.Events (golden: oracle/golden/EventsOracle.txt): dispatch order, listeners added while firing,
//! removal, enum triggers.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::events::Events;

arc_core::java_enum! {
    enum Trigger { a, b, c }
}

struct Ev {
    v: i32,
}

struct Ev2;

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
}

#[test]
fn events_match_java() {
    Events::on::<Ev>(|e| log(format!("l1 {}", e.v)));
    let l2 = Events::on::<Ev>(|e| {
        log(format!("l2 {}", e.v));
        Events::on::<Ev>(|x| log(format!("added {}", x.v)));
    });
    Events::run_type::<Ev>(|| log("run-class".into()));
    Events::run(Trigger::a, || log("ta1".into()));
    Events::run(Trigger::b, || log("tb1".into()));
    Events::run(Trigger::a, || log("ta2".into()));
    Events::on::<Trigger>(|t| log(format!("class-trigger {t}")));
    Events::on::<Ev2>(|_| {
        log("ev2".into());
        Events::fire_enum(Trigger::b);
        Events::fire(&Ev { v: -1 });
    });

    Events::fire(&Ev { v: 1 });
    log("--".into());
    Events::fire(&Ev { v: 2 });
    log("--".into());
    let r1 = Events::remove::<Ev>(&l2);
    let r2 = Events::remove::<Ev>(&l2);
    let r3 = Events::remove::<Ev2>(&l2);
    log(format!("remove {r1} {r2} {r3}"));
    Events::fire(&Ev { v: 3 });
    log("--".into());
    Events::fire_enum(Trigger::a);
    Events::fire_enum(Trigger::c);
    Events::fire_enum(Trigger::b);
    log("--".into());
    Events::fire(&Ev2);
    log("--".into());
    Events::fire_class(std::any::TypeId::of::<Ev>(), &Ev { v: 4 });
    Events::clear();
    Events::fire(&Ev { v: 5 });
    Events::fire_enum(Trigger::a);
    log("end".into());
    let _ = Rc::strong_count(&l2);

    let out = OUT.with(|o| o.borrow().clone());
    let expected: Vec<&str> = include_str!("../../../oracle/golden/EventsOracle.txt").lines().collect();
    assert_eq!(out, expected);
}

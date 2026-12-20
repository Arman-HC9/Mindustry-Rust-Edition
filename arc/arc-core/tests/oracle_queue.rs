//! Differential test against Java (golden: oracle/golden/QueueOracle.txt).
use std::rc::Rc;

use arc_core::math::rand::Rand;
use arc_core::rt::java::{JavaHash, int_compare};
use arc_core::struct_::array_map::ArrayMap;
use arc_core::struct_::delayed_removal_seq::DelayedRemovalSeq;
use arc_core::struct_::int_queue::IntQueue;
use arc_core::struct_::p_queue::PQueue;
use arc_core::struct_::queue::Queue;

fn run() -> Vec<String> {
    let mut out = Vec::new();
    let mut q: Queue<i32> = Queue::with_capacity(4);
    let mut iq = IntQueue::with_capacity(4);
    let mut r = Rand::with_seed(99);
    let mut log = String::from("ops");
    for step in 0..400 {
        let op = r.random_int(5);
        let v = r.random_int(1000);
        if op <= 1 {
            q.add_last(v);
            iq.add_last(v);
        } else if op == 2 {
            q.add_first(v);
            iq.add_first(v);
        } else if op == 3 && q.size() > 0 {
            log += &format!(" {}/{}", q.remove_first(), iq.remove_last());
        } else if op == 4 && q.size() > 0 {
            let idx = r.random_int(q.size() - 1);
            let a = q.remove_index(idx);
            let b = iq.remove_index(idx.min(iq.size() - 1));
            log += &format!(" {a}:{b}");
        } else if op == 5 && q.size() > 0 {
            log += &format!(" {}", q.remove_last());
        }
        if step % 50 == 0 {
            out.push(format!("q {} {} {} {}", step, q, q.java_hash(), iq));
        }
    }
    out.push(log);
    let i2 = if iq.size() > 2 { iq.get(2) } else { 0 };
    out.push(format!("final {} {} {} {}", q, iq, q.index_of(&5), iq.index_of(i2)));

    let mut pq: PQueue<i32> = PQueue::with_comparator(3, Rc::new(|a: &i32, b: &i32| int_compare(a % 10, b % 10)));
    for _ in 0..60 {
        pq.add(r.random_int(500));
    }
    let mut ps = String::from("pq");
    while !pq.empty() {
        ps += &format!(" {}", pq.poll().unwrap());
    }
    out.push(ps);

    let mut ds: DelayedRemovalSeq<i32> = DelayedRemovalSeq::new();
    for i in 0..20 {
        ds.add(i);
    }
    ds.begin();
    ds.remove(3);
    ds.remove_value(&7);
    ds.remove(15);
    ds.remove_range(10, 12);
    ds.remove(3);
    ds.end();
    out.push(format!("delayed {}", *ds));
    ds.begin();
    ds.clear();
    ds.end();
    out.push(format!("delayed2 {}", *ds));

    let mut am: ArrayMap<String, i32> = ArrayMap::with_ordered_capacity(false, 4);
    for i in 0..12 {
        am.put(format!("k{}", i % 9), i);
    }
    am.remove_index(2);
    am.insert(1, "ins".into(), 100);
    am.remove_key(&"k5".to_string());
    out.push(format!("arraymap {} {}", am, am.java_hash()));
    out
}

#[test]
fn queues_match_java() {
    let out = run();
    let golden: Vec<&str> = include_str!("../../../oracle/golden/QueueOracle.txt").lines().collect();
    let mut failures = Vec::new();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        if a != b {
            failures.push(format!("line {}:\n rust: {}\n java: {}", i + 1, a, b));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(out.len(), golden.len());
}

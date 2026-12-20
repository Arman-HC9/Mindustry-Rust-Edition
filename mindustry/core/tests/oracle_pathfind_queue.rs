//! Oracle for PathfindQueue (golden: oracle/golden/PathfindQueueOracle.txt).
use arc_core::rt::java::float_to_string as f;
use mindustry::ai::pathfind_queue::PathfindQueue;

const GOLDEN: &str = include_str!("../../../oracle/golden/PathfindQueueOracle.txt");

#[test]
fn oracle_pathfind_queue() {
    let mut out = Vec::new();
    let mut q = PathfindQueue::new();
    let (empty, peek) = (q.empty(), q.peek());
    let poll = q.poll();
    out.push(format!("empty {} peek {} poll {} cap {}", empty, peek, poll, q.queue.len()));
    let mut seed: i64 = 12345;
    let mut input = String::from("in:");
    for i in 0..200 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        // few distinct weights: many ties
        let w = ((((seed as u64) >> 33) % 17) as f32) * 0.5;
        q.add(i, w);
        if i % 37 == 0 {
            input += &format!(" {}", q.queue.len());
        }
    }
    out.push(format!("{input} size {} cap {} peek {}", q.size, q.queue.len(), q.peek()));
    let mut s = String::from("out:");
    let mut n = 0;
    while !q.empty() {
        let e = q.queue[0];
        let w = q.weights[0];
        let p = q.poll();
        assert_eq!(p, e);
        s += &format!(" {}@{}", p, f(w));
        n += 1;
        if n == 60 {
            s += " ...";
        }
        if n == 100 {
            q.add(1000, 3.5);
            q.add(1001, 3.5);
            q.add(1002, 0.0);
        }
    }
    out.push(s);
    q.clear();
    let (size, empty) = (q.size, q.empty());
    out.push(format!("cleared {} {} {}", size, empty, q.poll()));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}

// port of: Arc-160.8/arc-core/test/math/PoolTest.java
//! Pool allocation behaviour (it only logs memory figures; the JVM memory probe is the process resident memory here).
use std::rc::Rc;

use arc_core::func::prov::Prov;
use arc_core::struct_::seq::Seq;
use arc_core::util::log::Log;
use arc_core::util::pooling::pools::Pools;
use arc_core::util::strings::Strings;

#[derive(Default)]
struct Object;

fn memory() -> i64 {
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1).and_then(|v| v.parse::<i64>().ok()))
        .map_or(0, |pages| pages * 4096)
}

#[test]
fn allocation() {
    let start: i64 = 0;

    let objects = 100000;
    let mut list: Seq<Option<Object>> = Seq::with_capacity(objects);
    Pools::get(Object::default, objects, |_| ());

    for _ in 0..objects {
        list.add(Some(Pools::obtain(Object::default)));
    }

    Pools::free_all_same(std::mem::take(&mut list), true);
    list.clear();

    let pre = memory();

    for _ in 0..objects {
        list.add(Some(Pools::get(Object::default, 100, |p| p.obtain())));
    }

    Pools::free_all_same(std::mem::take(&mut list), true);
    list.clear();

    for _ in 0..objects {
        list.add(Some(Pools::get(Object::default, 100, |p| p.obtain())));
    }

    let post = memory();

    let a: Prov<Object> = Rc::new(Object::default);
    let b: Prov<Object> = Rc::new(Object::default);

    Log::info(
        "a == b: @; codes: @ @; equality: @",
        &[&Rc::ptr_eq(&a, &b), &format!("{:x}", Rc::as_ptr(&a) as *const () as usize), &format!("{:x}", Rc::as_ptr(&b) as *const () as usize), &Rc::ptr_eq(&a, &b)],
    );
    Log::info("Memory delta: @ b", &[&(post - pre)]);
    Log::info("Total memory allocated: @ mb", &[&Strings::fixed((post - start) as f32 / 1024.0 / 1024.0, 1)]);
}

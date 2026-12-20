// port of: Arc-160.8/arc-core/test/utils/BitsTest.java
use arc_core::rt::java::JavaHash;
use arc_core::struct_::bits::Bits;

#[test]
fn test_hashcode_and_equals() {
    let mut b1 = Bits::new();
    let mut b2 = Bits::new();

    b1.set(1);
    b2.set(1);

    assert_eq!(b1.java_hash(), b2.java_hash());
    assert!(b1 == b2);

    //temporarily setting/clearing a single bit causing
    //the backing array to grow
    b2.set(420);
    b2.clear_bit(420);

    assert_eq!(b1.java_hash(), b2.java_hash());
    assert!(b1 == b2);

    b1.set(810);
    b1.clear_bit(810);

    assert_eq!(b1.java_hash(), b2.java_hash());
    assert!(b1 == b2);
}

#[test]
fn test_xor() {
    let mut b1 = Bits::new();
    let mut b2 = Bits::new();

    b2.set(200);

    // b1:s array should grow to accommodate b2
    b1.xor(&b2);

    assert!(b1.get(200));

    b1.set(1024);
    b2.xor(&b1);

    assert!(b2.get(1024));
}

#[test]
fn test_or() {
    let mut b1 = Bits::new();
    let mut b2 = Bits::new();

    b2.set(200);

    // b1:s array should grow to accommodate b2
    b1.or(&b2);

    assert!(b1.get(200));

    b1.set(1024);
    b2.or(&b1);

    assert!(b2.get(1024));
}

#[test]
fn test_and() {
    let mut b1 = Bits::new();
    let mut b2 = Bits::new();

    b2.set(200);
    // b1 should cancel b2:s bit
    b2.and(&b1);

    assert!(!b2.get(200));

    b1.set(400);
    b1.and(&b2);

    assert!(!b1.get(400));
}

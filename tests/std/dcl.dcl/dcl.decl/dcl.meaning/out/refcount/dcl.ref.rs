extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut y: i32 = 2;
    let alias: LvalueRef<i32> = <LvalueRef<i32>>::bind(x.as_pointer());
    alias.write(y);
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ (alias.as_pointer()).clone() } == { (x.as_pointer()) }));
    y = 9;
    assert!(((alias.read()) == 2));
}
pub fn test_1() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let pointer: Value<Ptr<i32>> = Rc::new(RefCell::new((x.as_pointer())));
    let alias: LvalueRef<Ptr<i32>> = <LvalueRef<Ptr<i32>>>::bind(pointer.as_pointer());
    alias.write((y.as_pointer()));
    assert!(({ ({ (*pointer.borrow()).clone() } == { (y.as_pointer()) }) }));
    (alias.read()).write(7);
    assert!(({ ((*y.borrow()) == 7) }));
    assert!(({ ((*x.borrow()) == 1) }));
}
pub fn assign_through_2(target: LvalueRef<i32>, mut value: i32) {
    target.write(value);
}
pub fn as_lvalue_reference_3(target: LvalueRef<i32>) -> LvalueRef<i32> {
    return ((target).clone()).bind_lvalue();
}
pub fn test_4() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    ({ assign_through_2(<LvalueRef<i32>>::bind(x.as_pointer()), 5) });
    assert!(({ ((*x.borrow()) == 5) }));
    let lvalue_of_lvalue: LvalueRef<i32> = <LvalueRef<i32>>::bind(x.as_pointer());
    let rvalue_of_lvalue: LvalueRef<i32> = <LvalueRef<i32>>::bind(x.as_pointer());
    let lvalue_of_rvalue: LvalueRef<i32> = <LvalueRef<i32>>::bind(x.as_pointer());
    lvalue_of_lvalue.write(6);
    assert!(({ ((*x.borrow()) == 6) }));
    rvalue_of_lvalue.write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    lvalue_of_rvalue.write(8);
    assert!(({ ((*x.borrow()) == 8) }));
    assert!(({ (lvalue_of_lvalue.as_pointer()).clone() } == { (x.as_pointer()) }));
    assert!(({ (rvalue_of_lvalue.as_pointer()).clone() } == { (x.as_pointer()) }));
    assert!(({ (lvalue_of_rvalue.as_pointer()).clone() } == { (x.as_pointer()) }));
    ({ as_lvalue_reference_3(<LvalueRef<i32>>::bind(x.as_pointer())) })
        .as_pointer()
        .write(9);
    assert!(({ ((*x.borrow()) == 9) }));
}
pub fn take_5(value: RvalueRef<i32>) -> i32 {
    return (value.read());
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    assert!((({ take_5((((x.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),) }) == 4));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_0 = Rc::new(RefCell::new(11)));
                take_5(RvalueRef::bind(__tmp_0.as_pointer()))
            }) == 11)
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_4() });
    ({ test_6() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

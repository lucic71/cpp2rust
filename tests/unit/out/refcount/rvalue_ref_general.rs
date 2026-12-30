extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let i1: Value<i32> = Rc::new(RefCell::new(3));
    let mut i2: i32 = ((i1.as_pointer()).bind_lvalue().read());
    assert!(({ ((*i1.borrow()) == 3) }));
    assert!((i2 == 3));
    temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let i3: RvalueRef<i32> =
        <RvalueRef<i32>>::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(40))));
    {
        i3.with_mut(|__v| *__v = *__v + 2)
    };
    assert!(((i3.read()) == 42));
    temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let i4: RvalueRef<i32> =
        <RvalueRef<i32>>::bind(temporary!(__tmp_1 = Rc::new(RefCell::new((2 + 3)))));
    assert!(((i4.read()) == 5));
    temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let i5: LvalueRef<Const<i32>> =
        <LvalueRef<Const<i32>>>::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(40))));
    let i6: LvalueRef<i32> = ((i3).clone()).bind_lvalue();
    let i7: LvalueRef<i32> = ((i4).clone()).bind_lvalue();
    assert!(({ (i6.read()) } == { (i3.read()) }));
    assert!(({ (i7.read()) } == { (i4.read()) }));
    let i8: Value<i32> = Rc::new(RefCell::new(3));
    let i9: RvalueRef<i32> = (((i8.as_pointer()).bind_lvalue()).clone()).bind_rvalue();
    assert!(((i9.read()) == 3));
    let mut p1: Ptr<i32> = (i1.as_pointer());
    let mut p2: Ptr<i32> = (i3.as_pointer()).clone();
    let mut p3: Ptr<i32> = (i6.as_pointer()).clone();
    assert!(({ ({ (p1.read()) } == { (*i1.borrow()) }) }));
    assert!(({ (p2.read()) } == { (i3.read()) }));
    assert!(({ (p3.read()) } == { (i6.read()) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

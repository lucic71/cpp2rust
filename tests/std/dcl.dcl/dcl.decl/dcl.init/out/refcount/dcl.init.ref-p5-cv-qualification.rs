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
    let read_only: LvalueRef<Const<i32>> = <LvalueRef<Const<i32>>>::bind(x.as_pointer());
    let unstable: LvalueRef<Volatile<i32>> = <LvalueRef<Volatile<i32>>>::bind(x.as_pointer());
    let read_only_unstable: LvalueRef<Const<Volatile<i32>>> =
        <LvalueRef<Const<Volatile<i32>>>>::bind(x.as_pointer());
    unstable.write(2);
    assert!(((read_only.read()) == 2));
    assert!(((read_only_unstable.read()) == 2));
    assert!(({ (read_only.as_pointer()).clone() } == { (x.as_pointer()) }));
    assert!(({ (unstable.as_pointer()).clone() } == { (x.as_pointer()) }));
    assert!(({ (read_only_unstable.as_pointer()).clone() } == { (x.as_pointer()) }));
}
pub fn which_1(_a0: LvalueRef<i32>) -> i32 {
    return 1;
}
pub fn which_2(_a0: LvalueRef<Const<i32>>) -> i32 {
    return 2;
}
pub fn which_3(_a0: LvalueRef<Volatile<i32>>) -> i32 {
    return 3;
}
pub fn which_4(_a0: LvalueRef<Const<Volatile<i32>>>) -> i32 {
    return 4;
}
pub fn test_5() {
    let plain: Value<i32> = Rc::new(RefCell::new(0));
    let read_only: Value<i32> = Rc::new(RefCell::new(0));
    let unstable: Value<i32> = Rc::new(RefCell::new(0));
    let read_only_unstable: Value<i32> = Rc::new(RefCell::new(0));
    assert!((({ which_1(<LvalueRef<i32>>::bind(plain.as_pointer()),) }) == 1));
    assert!((({ which_2(<LvalueRef<Const<i32>>>::bind(read_only.as_pointer()),) }) == 2));
    assert!((({ which_3(<LvalueRef<Volatile<i32>>>::bind(unstable.as_pointer()),) }) == 3));
    assert!(
        (({
            which_4(<LvalueRef<Const<Volatile<i32>>>>::bind(
                read_only_unstable.as_pointer(),
            ))
        }) == 4)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

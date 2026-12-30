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
    let a0: Value<f64> = Rc::new(RefCell::new(3.14_f64));
    let a1: Value<f64> = Rc::new(RefCell::new(2.71_f64));
    {
        let __a = (a0.as_pointer()).bind_lvalue_const().as_pointer();
        let __b = (a1.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __b.clone().bind_lvalue_const(),
            __a.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}

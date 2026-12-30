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
    object!(p, ((Value<f64>, Value<i32>)), |p| (p.clone()).write((
        new_object::<f64, _, _>(((Rc::new(RefCell::new(1.5_f64))).as_pointer()).bind_rvalue()),
        new_object::<i32, _, _>(((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue()),
    )));
    let mut first: f64 = ((p.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .with(|__p| __p.get_value::<0>().as_pointer())
        .bind_lvalue()
        .read());
    let mut second: i32 = ((p.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .with(|__p| __p.get_value::<1>().as_pointer())
        .bind_lvalue()
        .read());
    let ref_: Ptr<i32> = ((p.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .with(|__p| __p.get_value::<1>().as_pointer())
        .bind_lvalue())
    .as_pointer();
    ref_.write(7);
    assert!((first == 1.5_f64));
    assert!((second == 2));
    assert!(
        ((((p.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read())
            == 7)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

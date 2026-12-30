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
    object!(p, (CxxPair<f64, i32>), |p| {
        <f64 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((p.clone()), first), 1.5_f64);
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((p.clone()), second), 2)
    });
    let mut first: f64 = (ForwardLvalue::forward_lvalue(
        TupleElement::<0>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue(),
    )
    .read());
    let mut second: i32 = (ForwardLvalue::forward_lvalue(
        TupleElement::<1>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue(),
    )
    .read());
    let ref_: LvalueRef<i32> = ((ForwardLvalue::forward_lvalue(
        TupleElement::<1>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue(),
    ))
    .clone())
    .bind_lvalue();
    ref_.write(7);
    assert!((first == 1.5_f64));
    assert!((second == 2));
    assert!(({ (*p.borrow()).second } == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

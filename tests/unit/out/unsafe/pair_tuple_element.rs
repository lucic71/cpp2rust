#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, (CxxPair<f64, i32>), |p| {
        <f64 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(p)).first, 1.5_f64);
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(p)).second, 2)
    });
    let mut first: f64 = (ForwardLvalue::forward_lvalue(
        TupleElement::<0>::element((&mut p).bind_lvalue().as_ptr()).bind_lvalue(),
    )
    .read());
    let mut second: i32 = (ForwardLvalue::forward_lvalue(
        TupleElement::<1>::element((&mut p).bind_lvalue().as_ptr()).bind_lvalue(),
    )
    .read());
    let mut ref_: LvalueRef<i32> = (ForwardLvalue::forward_lvalue(
        TupleElement::<1>::element((&mut p).bind_lvalue().as_ptr()).bind_lvalue(),
    ))
    .bind_lvalue();
    (*ref_) = 7;
    assert!(((first) == (1.5_f64)));
    assert!(((second) == (2)));
    assert!(((p.second) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

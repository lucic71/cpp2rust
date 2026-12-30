#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn second_of_0(p: LvalueRef<Const<CxxPair<f64, i32>>>) -> i32 {
    return (TupleElement::<1>::element(
        (p.as_ptr() as *const CxxPair<f64, i32>)
            .bind_lvalue_const()
            .as_const_ptr()
            .cast_mut(),
    )
    .bind_lvalue_const()
    .read());
}
pub unsafe fn first_of_1(p: LvalueRef<Const<CxxPair<f64, i32>>>) -> f64 {
    return (TupleElement::<0>::element(
        (p.as_ptr() as *const CxxPair<f64, i32>)
            .bind_lvalue_const()
            .as_const_ptr()
            .cast_mut(),
    )
    .bind_lvalue_const()
    .read());
}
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
    assert!(
        ((ForwardLvalue::forward_lvalue(
            TupleElement::<0>::element((&mut p).bind_lvalue().as_ptr()).bind_lvalue()
        )
        .read())
            == (1.5_f64))
    );
    assert!(
        ((ForwardLvalue::forward_lvalue(
            TupleElement::<1>::element((&mut p).bind_lvalue().as_ptr()).bind_lvalue()
        )
        .read())
            == (2))
    );
    assert!(((first_of_1(<LvalueRef<Const<CxxPair<f64, i32>>>>::bind(&p),)) == (1.5_f64)));
    assert!(((second_of_0(<LvalueRef<Const<CxxPair<f64, i32>>>>::bind(&p),)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

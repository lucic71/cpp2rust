#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn set_0(mut r: LvalueRef<i32>) {
    (*r) = 7;
}
pub unsafe fn take_1(mut r: RvalueRef<i32>) {
    (*r) = 8;
}
pub unsafe fn test_2() {
    let mut v: i32 = 1;
    let cr: LvalueRef<Const<i32>> = <LvalueRef<Const<i32>>>::bind(&v);
    set_0((&raw const (*cr) as *mut i32).bind_lvalue());
    assert!(((v) == (7)));
    take_1((&raw const (*cr) as *mut i32).bind_rvalue());
    assert!(((v) == (8)));
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::construct(
        (vec_),
        ((&mut (CxxInitializerList::new(
            (&mut ([1,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            1
        )))
            .bind_parameter_object(),)
    ));
    let cvec: LvalueRef<Const<CxxVector<i32>>> = <LvalueRef<Const<CxxVector<i32>>>>::bind(&vec_);
    CxxVector::push_back_rvalue(
        (&raw const (*cvec) as *mut CxxVector<i32>).bind_lvalue(),
        (&mut (2)).bind_rvalue(),
    );
    assert!(((CxxVector::size((&mut vec_).bind_lvalue_const())) == (2_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

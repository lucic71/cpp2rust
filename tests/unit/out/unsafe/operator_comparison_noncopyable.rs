#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return (((*x).data_) == ((*y).data_));
}
pub unsafe fn operator_lt_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return (((*x).data_) < ((*y).data_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct S {
    data_: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut data: i32) {
        (&raw mut (*this).data_).write(data);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<S>) {
        (&raw mut (*this).data_).write((*_a0).data_);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, S::constructor_1(1));
    object!(b, S::constructor_1(2));
    object!(c, S::constructor_1(1));
    assert!(
        ({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_eq_0(_x, <LvalueRef<Const<S>>>::bind(&c))
        })
    );
    assert!(
        ({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_lt_1(_x, <LvalueRef<Const<S>>>::bind(&b))
        })
    );
    assert!(
        (!({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&b);
            operator_lt_1(_x, <LvalueRef<Const<S>>>::bind(&a))
        }))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

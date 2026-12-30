#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub a: i32,
    pub b: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s1: S = S { a: 1, b: 2 };
    let mut s2: S = S { a: 1, b: 2 };
    let mut s3: S = S { a: 1, b: 3 };
    assert!(
        ({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&s1);
            operator_eq_0(_x, <LvalueRef<Const<S>>>::bind(&s2))
        })
    );
    assert!(
        ({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&s1);
            operator_ne_1(_x, <LvalueRef<Const<S>>>::bind(&s3))
        })
    );
    assert!(
        (!({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&s1);
            operator_eq_0(_x, <LvalueRef<Const<S>>>::bind(&s3))
        }))
    );
    assert!(
        ({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&s1);
            operator_lt_2(_x, <LvalueRef<Const<S>>>::bind(&s3))
        })
    );
    assert!(
        (!({
            let _x: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&s3);
            operator_lt_2(_x, <LvalueRef<Const<S>>>::bind(&s1))
        }))
    );
    assert!(
        ((compare_3(
            <LvalueRef<Const<S>>>::bind(&s1),
            <LvalueRef<Const<S>>>::bind(&s3),
        )) == (-1_i32))
    );
    assert!(
        ((compare_3(
            <LvalueRef<Const<S>>>::bind(&s3),
            <LvalueRef<Const<S>>>::bind(&s1),
        )) == (1))
    );
    assert!(
        ((compare_3(
            <LvalueRef<Const<S>>>::bind(&s1),
            <LvalueRef<Const<S>>>::bind(&s2),
        )) == (0))
    );
    return 0;
}
pub unsafe fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return (((*x).a) == ((*y).a)) && (((*x).b) == ((*y).b));
}
pub unsafe fn operator_ne_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return !({
        let _x: LvalueRef<Const<S>> = (x).bind_lvalue_const();
        operator_eq_0(_x, (y).bind_lvalue_const())
    });
}
pub unsafe fn operator_lt_2(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return (((*x).a) < ((*y).a)) || ((((*x).a) == ((*y).a)) && (((*x).b) < ((*y).b)));
}
pub unsafe fn compare_3(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> i32 {
    if ({
        let _x: LvalueRef<Const<S>> = (x).bind_lvalue_const();
        operator_lt_2(_x, (y).bind_lvalue_const())
    }) {
        return -1_i32;
    }
    if ({
        let _x: LvalueRef<Const<S>> = (y).bind_lvalue_const();
        operator_lt_2(_x, (x).bind_lvalue_const())
    }) {
        return 1;
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

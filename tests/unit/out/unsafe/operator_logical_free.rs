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
    pub v: i32,
}
pub unsafe fn operator_not_0(a: LvalueRef<Const<S>>) -> bool {
    return (((*a).v) == (0));
}
pub unsafe fn operator_and_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    return (((*a).v) != (0)) && (((*b).v) != (0));
}
pub unsafe fn operator_or_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    return (((*a).v) != (0)) || (((*b).v) != (0));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: S = S { v: 1 };
    let mut f: S = S { v: 0 };
    assert!(
        ({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&f);
            operator_not_0(_a)
        })
    );
    assert!(
        (!({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&t);
            operator_not_0(_a)
        }))
    );
    assert!(
        ({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&t);
            let _b: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&t);
            operator_and_1(_a, _b)
        })
    );
    assert!(
        (!({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&t);
            operator_and_1(_a, <LvalueRef<Const<S>>>::bind(&f))
        }))
    );
    assert!(
        ({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&t);
            operator_or_2(_a, <LvalueRef<Const<S>>>::bind(&f))
        })
    );
    assert!(
        (!({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&f);
            let _b: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&f);
            operator_or_2(_a, _b)
        }))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

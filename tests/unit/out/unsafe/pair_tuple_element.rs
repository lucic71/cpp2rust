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
    object!(p, ((f64, i32)), |p| {
        temporary!(__tmp_0: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            <f64 as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(p)).0,
                (temporary!(__tmp_0 = 1.5_f64)).bind_rvalue(),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(p)).1,
                (temporary!(__tmp_1 = 2)).bind_rvalue(),
            )
        }
    });
    let mut first: f64 = ((&mut *(&mut p).bind_lvalue().as_ptr())
        .get_mut::<0>()
        .bind_lvalue()
        .read());
    let mut second: i32 = ((&mut *(&mut p).bind_lvalue().as_ptr())
        .get_mut::<1>()
        .bind_lvalue()
        .read());
    let ref_: *mut i32 = (((&mut *(&mut p).bind_lvalue().as_ptr())
        .get_mut::<1>()
        .bind_lvalue())
    .as_ptr() as *mut i32);
    (*ref_) = 7;
    assert!(((first) == (1.5_f64)));
    assert!(((second) == (2)));
    assert!(
        ((*(((&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (7))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

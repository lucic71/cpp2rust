#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(a: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    return (a).bind_lvalue_const();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 1;
    let mut pa: *mut i32 = (&mut a as *mut i32);
    let b: LvalueRef<Const<i32>> =
        (foo_0(<LvalueRef<Const<i32>>>::bind(&(*pa)))).bind_lvalue_const();
    assert!(((*b) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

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
    object!(a, (Map<i32, CxxPair<i32, i32>>), |a| (a).write(Map::new()));
    (*(((*(&mut a).bind_lvalue().as_ptr())
        .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 10;
    object!(
        b,
        (Map<i32, CxxPair<i32, i32>>),
        |b| Constructor::construct((b), ((&mut a).bind_lvalue_const(),))
    );
    (*(((*(&mut b).bind_lvalue().as_ptr())
        .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 20;
    assert!(
        (((*(&mut a).bind_lvalue().as_ptr())
            .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || 0_i32)
            .read())
            == (10))
    );
    object!(x, (Map<i32, CxxPair<i32, i32>>), |x| (x).write(Map::new()));
    (*(((*(&mut x).bind_lvalue().as_ptr())
        .subscript_move((&mut (2)).bind_rvalue().as_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 3;
    object!(
        y,
        (Map<i32, CxxPair<i32, i32>>),
        |y| Constructor::construct((y), ((&mut x).bind_lvalue_const(),))
    );
    (*(((*(&mut y).bind_lvalue().as_ptr())
        .subscript_move((&mut (2)).bind_rvalue().as_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 4;
    assert!(
        (((*(&mut x).bind_lvalue().as_ptr())
            .subscript_move((&mut (2)).bind_rvalue().as_ptr(), || 0_i32)
            .read())
            == (3))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

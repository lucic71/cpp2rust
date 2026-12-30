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
pub struct Pair {
    pub x1: LvalueRef<i32>,
    pub x2: LvalueRef<i32>,
}
pub unsafe fn mkPair_0(mut x1: LvalueRef<i32>, mut x2: LvalueRef<i32>) -> Pair {
    return Pair {
        x1: (x1).bind_lvalue(),
        x2: (x2).bind_lvalue(),
    };
}
pub unsafe fn fill_1(mut arr: LvalueRef<Option<Box<[*mut i32]>>>, mut n1: LvalueRef<i32>) {
    let mut n2: i32 = (*n1);
    let mut pair: Pair = mkPair_0((n1).bind_lvalue(), <LvalueRef<i32>>::bind(&mut n2));
    (*(((*(arr.as_ptr() as *mut Option<Box<[*mut i32]>>)
        .bind_lvalue_const()
        .as_const_ptr())
    .as_deref()
    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
    .add((0_usize))
    .bind_lvalue())
    .as_ptr() as *mut *mut i32)) = (pair.x1.as_ptr() as *mut i32);
    (*(((*(arr.as_ptr() as *mut Option<Box<[*mut i32]>>)
        .bind_lvalue_const()
        .as_const_ptr())
    .as_deref()
    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
    .add((1_usize))
    .bind_lvalue())
    .as_ptr() as *mut *mut i32)) = (pair.x2.as_ptr() as *mut i32);
}
pub unsafe fn any_2(mut arr: LvalueRef<Option<Box<[*mut i32]>>>, mut n1: LvalueRef<i32>) -> bool {
    let mut out: bool = false;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*n1)) {
            'for_body: {
                out = (out)
                    || ((*((*(arr.as_ptr() as *mut Option<Box<[*mut i32]>>)
                        .bind_lvalue_const()
                        .as_const_ptr())
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut *mut i32)
                    .add((i as usize))
                    .bind_lvalue()
                    .read()))
                        == (0));
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 2;
    object!(arr, (Option<Box<[*mut i32]>>), |arr| (arr).write(Some(
        (0..(n as usize))
            .map(|_| std::ptr::null_mut())
            .collect::<Box<[_]>>(),
    )));
    fill_1(
        <LvalueRef<Option<Box<[*mut i32]>>>>::bind(&mut arr),
        <LvalueRef<i32>>::bind(&mut n),
    );
    return (any_2(
        <LvalueRef<Option<Box<[*mut i32]>>>>::bind(&mut arr),
        <LvalueRef<i32>>::bind(&mut n),
    ) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}

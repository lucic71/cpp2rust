#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn All_0(mut arr: LvalueRef<Option<Box<[i32]>>>, mut N: i32, mut element: i32) {
    object!(all, (Option<Box<[i32]>>), |all| (all).write(Some(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                (*(((*(&mut all).bind_lvalue_const().as_const_ptr())
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut i32)) = element;
            }
            i.prefix_inc();
        }
    }
    <Option<Box<[i32]>> as MoveAssignable>::move_assign(
        (arr.as_ptr() as *mut Option<Box<[i32]>>).bind_lvalue(),
        (((&mut all).bind_lvalue()).as_ptr() as *mut Option<Box<[i32]>>).bind_rvalue(),
    );
}
pub unsafe fn Consume_1(mut arr: ParameterObject<Option<Box<[i32]>>>, mut N: i32) -> i32 {
    let mut sum: i32 = 0;
    let mut i: i32 = -1_i32;
    'loop_: while ((*i.prefix_inc()) < (N)) {
        sum += ((*(arr.as_ptr() as *mut Option<Box<[i32]>>)
            .bind_lvalue_const()
            .as_const_ptr())
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add((i as usize))
        .bind_lvalue()
        .read());
    }
    return sum;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let N: i32 = 10;
    object!(arr, (Option<Box<[i32]>>), |arr| (arr).write(Some(
        (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )));
    All_0(<LvalueRef<Option<Box<[i32]>>>>::bind(&mut arr), N, 1);
    {
        temporary!(__tmp_0: Option<Box<[i32]>> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(
                        (*(((&mut arr).bind_lvalue()).as_ptr() as *mut Option<Box<[i32]>>)
                            .bind_rvalue()
                            .as_ptr())
                        .take()
                    )
                );
                Consume_1(ParameterObject::bind(&mut __tmp_0), N)
            }) == (10))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

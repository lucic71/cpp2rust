#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(__return: *mut Option<Box<i32>>, mut u: ParameterObject<Option<Box<i32>>>) {
    (*(((*(u.as_ptr() as *mut Option<Box<i32>>)
        .bind_lvalue_const()
        .as_const_ptr())
    .as_deref()
    .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 10;
    (__return).write((*(u.as_ptr() as *mut Option<Box<i32>>).bind_rvalue().as_ptr()).take());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(f, (Option<Box<i32>>), |f| (f).write(Some(new_object::<
        i32,
        _,
        _,
    >(8))));
    (*(((*(&mut f).bind_lvalue_const().as_const_ptr())
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
        .bind_lvalue())
    .as_ptr() as *mut i32)) = 9;
    let mut f_ptr1: *mut i32 = (*(&mut f).bind_lvalue_const().as_const_ptr().cast_mut())
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    (*f_ptr1) = 10;
    let mut f_ptr2: *mut i32 = (&mut (*(((*(&mut f).bind_lvalue_const().as_const_ptr())
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
        .bind_lvalue())
    .as_ptr() as *mut i32)) as *mut i32);
    (*f_ptr2) = 11;
    {
        temporary!(__tmp_0: Option<Box<i32>> = ZeroInitialization::zero_init());
        <Option<Box<i32>> as MoveAssignable>::move_assign(
            (&mut f).bind_lvalue(),
            (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(Some(new_object::<i32, _, _>(9)))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: Option<Box<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Option<Box<i32>> = ZeroInitialization::zero_init());
        <Option<Box<i32>> as MoveAssignable>::move_assign(
            (&mut f).bind_lvalue(),
            (temporary!(
                __tmp_1,
                ({
                    temporary!(
                        __tmp_2,
                        (&raw mut __tmp_2).write(
                            (*(((&mut f).bind_lvalue()).as_ptr() as *mut Option<Box<i32>>)
                                .bind_rvalue()
                                .as_ptr())
                            .take()
                        )
                    );
                    fn_0(&raw mut __tmp_1, ParameterObject::bind(&mut __tmp_2))
                })
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((*(&mut f).bind_lvalue_const().as_const_ptr())
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue()
            .read())
            == (10))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

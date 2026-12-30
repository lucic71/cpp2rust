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
    let mut b1: u8 = 1_u8;
    let mut ushift1: u32 = 3_u32;
    let mut shl1: u8 = {
        temporary!(__tmp_0: u32 = ZeroInitialization::zero_init());
        (((b1) as u32) << *(temporary!(__tmp_0 = ushift1)).bind_parameter_object()) as u8
    };
    assert!(((shl1) == ((8) as u8)));
    let mut ushift2: u32 = 2_u32;
    let mut shr1: u8 = {
        temporary!(__tmp_1: u32 = ZeroInitialization::zero_init());
        (((shl1) as u32) >> *(temporary!(__tmp_1 = ushift2)).bind_parameter_object()) as u8
    };
    assert!(((shr1) == ((2) as u8)));
    let mut ushift3: u32 = 5_u32;
    {
        temporary!(__tmp_2: u32 = ZeroInitialization::zero_init());
        {
            let __byte = (&mut b1).bind_lvalue().as_ptr();
            *__byte = ((*__byte as u32) << *(temporary!(__tmp_2 = ushift3)).bind_parameter_object())
                as u8;
            ReferenceBinding::bind_lvalue(__byte)
        }
    };
    assert!(((b1) == ((32) as u8)));
    let mut ushift4: u32 = 3_u32;
    {
        temporary!(__tmp_3: u32 = ZeroInitialization::zero_init());
        {
            let __byte = (&mut b1).bind_lvalue().as_ptr();
            *__byte = ((*__byte as u32) >> *(temporary!(__tmp_3 = ushift4)).bind_parameter_object())
                as u8;
            ReferenceBinding::bind_lvalue(__byte)
        }
    };
    assert!(((b1) == ((4) as u8)));
    let mut ishift: i32 = 1;
    let mut shl2: u8 = {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        (((b1) as u32) << *(temporary!(__tmp_4 = ishift)).bind_parameter_object()) as u8
    };
    assert!(((shl2) == ((8) as u8)));
    let mut b2: u8 = 129_u8;
    let mut ushift5: u32 = 8_u32;
    let mut shl3: u8 = {
        temporary!(__tmp_5: u32 = ZeroInitialization::zero_init());
        (((b2) as u32) << *(temporary!(__tmp_5 = ushift5)).bind_parameter_object()) as u8
    };
    assert!(((shl3) == ((0) as u8)));
    let mut ushift6: u32 = 9_u32;
    let mut shr2: u8 = {
        temporary!(__tmp_6: u32 = ZeroInitialization::zero_init());
        (((b2) as u32) >> *(temporary!(__tmp_6 = ushift6)).bind_parameter_object()) as u8
    };
    assert!(((shr2) == ((0) as u8)));
    let mut ushift7: u32 = 9_u32;
    {
        temporary!(__tmp_7: u32 = ZeroInitialization::zero_init());
        {
            let __byte = (&mut b2).bind_lvalue().as_ptr();
            *__byte = ((*__byte as u32) << *(temporary!(__tmp_7 = ushift7)).bind_parameter_object())
                as u8;
            ReferenceBinding::bind_lvalue(__byte)
        }
    };
    assert!(((b2) == ((0) as u8)));
    let mut b3: u8 = 129_u8;
    let mut ushift8: u32 = 8_u32;
    {
        temporary!(__tmp_8: u32 = ZeroInitialization::zero_init());
        {
            let __byte = (&mut b3).bind_lvalue().as_ptr();
            *__byte = ((*__byte as u32) >> *(temporary!(__tmp_8 = ushift8)).bind_parameter_object())
                as u8;
            ReferenceBinding::bind_lvalue(__byte)
        }
    };
    assert!(((b3) == ((0) as u8)));
    let mut b4: u8 = 255_u8;
    let mut ishift2: i32 = 12;
    let mut shl4: u8 = {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        (((b4) as u32) << *(temporary!(__tmp_9 = ishift2)).bind_parameter_object()) as u8
    };
    assert!(((shl4) == ((0) as u8)));
    let mut lshift: u64 = 10_u64;
    let mut shl5: u8 = {
        temporary!(__tmp_10: u64 = ZeroInitialization::zero_init());
        (((b4) as u32) << *(temporary!(__tmp_10 = lshift)).bind_parameter_object()) as u8
    };
    assert!(((shl5) == ((0) as u8)));
    let mut b5: u8 = 1_u8;
    {
        temporary!(__tmp_11: u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: u32 = ZeroInitialization::zero_init());
        {
            let __byte = (({
                let __byte = (({
                    let __byte = (&mut b5).bind_lvalue().as_ptr();
                    *__byte = ((*__byte as u32)
                        << *(temporary!(__tmp_11 = ushift3)).bind_parameter_object())
                        as u8;
                    ReferenceBinding::bind_lvalue(__byte)
                })
                .as_ptr() as *mut u8)
                    .bind_lvalue()
                    .as_ptr();
                *__byte = ((*__byte as u32)
                    >> *(temporary!(__tmp_12 = ushift4)).bind_parameter_object())
                    as u8;
                ReferenceBinding::bind_lvalue(__byte)
            })
            .as_ptr() as *mut u8)
                .bind_lvalue()
                .as_ptr();
            *__byte = ((*__byte as u32)
                << *(temporary!(__tmp_13 = ushift2)).bind_parameter_object())
                as u8;
            ReferenceBinding::bind_lvalue(__byte)
        }
    };
    assert!(((b5) == ((16) as u8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

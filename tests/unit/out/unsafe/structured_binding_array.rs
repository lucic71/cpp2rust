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
    let mut arr: [i32; 3] = [1, 2, 3];
    let mut __decomp_0: [i32; 3] = std::array::from_fn::<_, 3, _>(|__i: usize| arr[(__i)]);
    __decomp_0[(0) as usize] = 10;
    assert!(((__decomp_0[(0) as usize]) == (10)));
    assert!(((__decomp_0[(1) as usize]) == (2)));
    assert!(((__decomp_0[(2) as usize]) == (3)));
    assert!(((arr[(0) as usize]) == (1)));
    let __decomp_1: *mut [i32; 3] = &mut arr;
    (*__decomp_1)[(0) as usize] = 7;
    (*__decomp_1)[(2) as usize] += (*__decomp_1)[(1) as usize];
    assert!(((arr[(0) as usize]) == (7)));
    assert!(((arr[(2) as usize]) == (5)));
    let mut std_arr: CxxArray<i32, 3> = {
        temporary!(__tmp_0: [ i32 ; 3] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_0 = [4, 5, 6,]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    let mut last: i32 = ((&raw mut (*(&mut std_arr).bind_lvalue().as_ptr()).elems[2])
        .bind_lvalue()
        .read());
    (*(((&raw mut (*(&mut std_arr).bind_lvalue().as_ptr()).elems[0]).bind_lvalue()).as_ptr()
        as *mut i32)) = 8;
    let mut __decomp_2: LvalueRef<CxxArray<i32, 3>> =
        <LvalueRef<CxxArray<i32, 3>>>::bind(&mut std_arr);
    let mut p: LvalueRef<i32> = ((&raw mut (*(__decomp_2.as_ptr() as *mut CxxArray<i32, 3>)
        .bind_lvalue()
        .as_ptr())
    .elems[0])
        .bind_lvalue())
    .bind_lvalue();
    let mut q: LvalueRef<i32> = ((&raw mut (*(__decomp_2.as_ptr() as *mut CxxArray<i32, 3>)
        .bind_lvalue()
        .as_ptr())
    .elems[1])
        .bind_lvalue())
    .bind_lvalue();
    let mut r: LvalueRef<i32> = ((&raw mut (*(__decomp_2.as_ptr() as *mut CxxArray<i32, 3>)
        .bind_lvalue()
        .as_ptr())
    .elems[2])
        .bind_lvalue())
    .bind_lvalue();
    (*q) += 10;
    assert!(((last) == (6)));
    assert!(
        (((&raw mut (*(&mut std_arr).bind_lvalue().as_ptr()).elems[(0_usize)])
            .bind_lvalue()
            .read())
            == (8))
    );
    assert!(
        (((&raw mut (*(&mut std_arr).bind_lvalue().as_ptr()).elems[(1_usize)])
            .bind_lvalue()
            .read())
            == (15))
    );
    assert!(((*r) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

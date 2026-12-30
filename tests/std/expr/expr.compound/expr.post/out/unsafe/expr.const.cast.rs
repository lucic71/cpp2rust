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
pub struct p4_reference_const_cast_Pair {
    pub x: i32,
}
pub unsafe fn take_0(mut r: RvalueRef<i32>) {
    (*r) = 8;
}
pub unsafe fn test_1() {
    let mut v: i32 = 1;
    let cr: LvalueRef<Const<i32>> = <LvalueRef<Const<i32>>>::bind(&v);
    (*(&raw const (*cr) as *mut i32)) = 2;
    assert!(((v) == (2)));
    take_0((&raw const (*cr) as *mut i32).bind_rvalue());
    assert!(((v) == (8)));
    let mut pair: p4_reference_const_cast_Pair = p4_reference_const_cast_Pair { x: 1 };
    let cpair: LvalueRef<Const<p4_reference_const_cast_Pair>> =
        <LvalueRef<Const<p4_reference_const_cast_Pair>>>::bind(&pair);
    (*(&raw const (*cpair) as *mut p4_reference_const_cast_Pair)).x = 2;
    assert!(((pair.x) == (2)));
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::construct(
        (vec_),
        ((&mut (CxxInitializerList::new(
            (&mut ([1,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            1
        )))
            .bind_parameter_object(),)
    ));
    let cvec: LvalueRef<Const<CxxVector<i32>>> = <LvalueRef<Const<CxxVector<i32>>>>::bind(&vec_);
    CxxVector::push_back_rvalue(
        (&raw const (*cvec) as *mut CxxVector<i32>).bind_lvalue(),
        (&mut (2)).bind_rvalue(),
    );
    assert!(((CxxVector::size((&mut vec_).bind_lvalue_const())) == (2_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

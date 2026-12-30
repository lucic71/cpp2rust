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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Inner {
    pub values: CxxVector<i32>,
}
impl Inner {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Inner>>) {
        Constructor::construct(
            (&raw mut (*this).values),
            ((&(*_a0).values).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Inner>) {
        Constructor::construct(
            (&raw mut (*this).values),
            ((&mut (*_a0).values).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).values), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub values: CxxVector<i32>,
    pub inner: Inner,
}
impl Outer {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Outer>>) {
        Constructor::construct(
            (&raw mut (*this).values),
            ((&(*_a0).values).bind_lvalue_const(),),
        );
        Inner::constructor_2(
            &raw mut (*this).inner,
            <LvalueRef<Const<Inner>>>::bind(&(*_a0).inner),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Outer>) {
        Constructor::construct(
            (&raw mut (*this).values),
            ((&mut (*_a0).values).bind_rvalue(),),
        );
        Inner::constructor_3(
            &raw mut (*this).inner,
            <RvalueRef<Inner>>::bind(&mut (*_a0).inner),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).values), ());
        Inner::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    {
        Constructor::construct(
            (&raw mut (*__return).values),
            ((&mut (CxxInitializerList::new(
                (&mut ([1, 2, 3]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                3,
            )))
                .bind_parameter_object(),),
        );
        {
            Constructor::construct(
                (&raw mut (*&raw mut (*__return).inner).values),
                ((&mut (CxxInitializerList::new(
                    (&mut ([4, 5, 6]))
                        .bind_lvalue_const()
                        .as_const_ptr()
                        .cast::<i32>(),
                    3,
                )))
                    .bind_parameter_object(),),
            );
        };
    };
    return;
}
pub unsafe fn two_1(
    a: LvalueRef<Const<CxxVector<i32>>>,
    b: LvalueRef<Const<CxxVector<i32>>>,
) -> i32 {
    return ((CxxVector::element_const(
        (a.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),
        (0_usize),
    )
    .read())
        + (CxxVector::element_const(
            (b.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),
            (2_usize),
        )
        .read()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_0: Outer = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Outer = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _a: LvalueRef<Const<CxxVector<i32>>> = <LvalueRef<Const<CxxVector<i32>>>>::bind(
                    &(*(temporary!(__tmp_0, make_0(&raw mut __tmp_0,)))).values,
                );
                let _b: LvalueRef<Const<CxxVector<i32>>> = <LvalueRef<Const<CxxVector<i32>>>>::bind(
                    &(*(temporary!(__tmp_1, make_0(&raw mut __tmp_1,))))
                        .inner
                        .values,
                );
                two_1(_a, _b)
            }),
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

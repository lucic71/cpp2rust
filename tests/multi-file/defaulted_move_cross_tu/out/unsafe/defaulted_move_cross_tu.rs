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
#[memberwise(move_assign)]
pub struct S {
    pub v: CxxVector<i32>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        Constructor::construct(
            (&raw mut (*this).v),
            ((x as usize), (&mut x).bind_lvalue_const()),
        );
        (&raw mut (*this).n).write([x, ((x) + (1))]);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<S>) {
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).n).write(std::array::from_fn::<_, 2, _>(|__i: usize| (*_a0).n[(__i)]));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct T {
    pub v: CxxVector<i32>,
}
impl T {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const T);
        return ((CxxVector::size((&(*this).v).bind_lvalue_const())) as i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<T>>) {
        Constructor::construct((&raw mut (*this).v), ((&(*_a0).v).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<T>) {
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).v), ());
    }
}
pub unsafe fn sum_0(s: LvalueRef<Const<S>>) -> i32 {
    return ((((CxxVector::size((&(*s).v).bind_lvalue_const())) as i32) + ((*s).n[(0) as usize]))
        + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!(((sum_0(<LvalueRef<Const<S>>>::bind(&s),)) == (7)));
    assert!(((shuffle_1(3,)) == (10)));
    object!(t, (T), |t| {
        Constructor::construct(
            (&raw mut (*t).v),
            ((&mut (CxxInitializerList::new(
                (&mut ([1, 2]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                2,
            )))
                .bind_parameter_object(),),
        );
    });
    assert!(((T::size(LvalueRef::bind(&raw const t),)) == (2)));
    return 0;
}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S::constructor_3(((&mut a).bind_lvalue()).bind_rvalue()));
    assert!((CxxVector::empty((&mut a.v).bind_lvalue_const())));
    object!(c, S::constructor_1(1));
    <S as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut c),
        ((&mut b).bind_lvalue()).bind_rvalue(),
    );
    assert!((CxxVector::empty((&mut b.v).bind_lvalue_const())));
    object!(t, (T), |t| {
        Constructor::construct(
            (&raw mut (*t).v),
            ((&mut (CxxInitializerList::new(
                (&mut ([1]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                1,
            )))
                .bind_parameter_object(),),
        );
    });
    object!(u, T::constructor_3(((&mut t).bind_lvalue()).bind_rvalue()));
    object!(w, T::constructor_1());
    <T as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut w),
        ((&mut u).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        ((((T::size(LvalueRef::bind(&raw const t),)) == (0))
            && ((T::size(LvalueRef::bind(&raw const u),)) == (0)))
            && ((T::size(LvalueRef::bind(&raw const w),)) == (1)))
    );
    return sum_0(<LvalueRef<Const<S>>>::bind(&c));
}
pub unsafe fn __cpp2rust_init_globals() {}

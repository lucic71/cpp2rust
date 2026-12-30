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
pub struct S {
    pub v: i32,
}
pub unsafe fn operator_add_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    return S {
        v: (((*a).v) + ((*b).v)),
    };
}
pub unsafe fn operator_sub_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    return S {
        v: (((*a).v) - ((*b).v)),
    };
}
pub unsafe fn operator_mul_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    return S {
        v: (((*a).v) * ((*b).v)),
    };
}
pub unsafe fn operator_div_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    return S {
        v: (((*a).v) / ((*b).v)),
    };
}
pub unsafe fn operator_rem_4(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    return S {
        v: (((*a).v) % ((*b).v)),
    };
}
pub unsafe fn operator_pos_5(a: LvalueRef<Const<S>>) -> S {
    return S { v: (*a).v };
}
pub unsafe fn operator_neg_6(a: LvalueRef<Const<S>>) -> S {
    return S { v: -(*a).v };
}
pub unsafe fn operator_inc_7(mut a: LvalueRef<S>) -> LvalueRef<S> {
    (*a).v.prefix_inc();
    return (a).bind_lvalue();
}
pub unsafe fn operator_post_inc_8(mut a: LvalueRef<S>, mut _a1: i32) -> S {
    let mut old: S = (*a);
    (*a).v.prefix_inc();
    return old;
}
pub unsafe fn operator_dec_9(mut a: LvalueRef<S>) -> LvalueRef<S> {
    (*a).v.prefix_dec();
    return (a).bind_lvalue();
}
pub unsafe fn operator_post_dec_10(mut a: LvalueRef<S>, mut _a1: i32) -> S {
    let mut old: S = (*a);
    (*a).v.prefix_dec();
    return old;
}
pub unsafe fn operator_add_11(a: LvalueRef<Const<S>>, mut b: i32) -> S {
    return S {
        v: (((*a).v) + (b)),
    };
}
pub unsafe fn operator_add_12(mut a: i32, b: LvalueRef<Const<S>>) -> S {
    return S {
        v: ((a) + ((*b).v)),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 7 };
    let mut b: S = S { v: 2 };
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_add_0(_a, <LvalueRef<Const<S>>>::bind(&b))
        })
        .v) == (9))
    );
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_sub_1(_a, <LvalueRef<Const<S>>>::bind(&b))
        })
        .v) == (5))
    );
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_mul_2(_a, <LvalueRef<Const<S>>>::bind(&b))
        })
        .v) == (14))
    );
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_div_3(_a, <LvalueRef<Const<S>>>::bind(&b))
        })
        .v) == (3))
    );
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_rem_4(_a, <LvalueRef<Const<S>>>::bind(&b))
        })
        .v) == (1))
    );
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_pos_5(_a)
        })
        .v) == (7))
    );
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_neg_6(_a)
        })
        .v) == (-7_i32))
    );
    assert!(
        (((*(({
            let mut _a: LvalueRef<S> = <LvalueRef<S>>::bind(&mut a);
            operator_inc_7(_a)
        })
        .as_ptr() as *mut S))
            .v)
            == (8))
    );
    assert!(
        ((({
            let mut _a: LvalueRef<S> = <LvalueRef<S>>::bind(&mut a);
            operator_post_inc_8(_a, 0)
        })
        .v) == (8))
    );
    assert!(((a.v) == (9)));
    assert!(
        (((*(({
            let mut _a: LvalueRef<S> = <LvalueRef<S>>::bind(&mut a);
            operator_dec_9(_a)
        })
        .as_ptr() as *mut S))
            .v)
            == (8))
    );
    assert!(
        ((({
            let mut _a: LvalueRef<S> = <LvalueRef<S>>::bind(&mut a);
            operator_post_dec_10(_a, 0)
        })
        .v) == (8))
    );
    assert!(((a.v) == (7)));
    assert!(
        ((({
            let _a: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&a);
            operator_add_11(_a, 1)
        })
        .v) == (8))
    );
    assert!((((operator_add_12(1, <LvalueRef<Const<S>>>::bind(&a),)).v) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

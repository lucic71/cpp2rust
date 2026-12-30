extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s1: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 2 }));
    let s2: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 2 }));
    let s3: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 3 }));
    assert!(
        ({
            operator_eq_0(
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s2.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_ne_1(
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s3.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_0(
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s3.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            operator_lt_2(
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s3.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_lt_2(
                <LvalueRef<Const<S>>>::bind(s3.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
            )
        }))
    );
    assert!(
        (({
            compare_3(
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s3.as_pointer()),
            )
        }) == -1_i32)
    );
    assert!(
        (({
            compare_3(
                <LvalueRef<Const<S>>>::bind(s3.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
            )
        }) == 1)
    );
    assert!(
        (({
            compare_3(
                <LvalueRef<Const<S>>>::bind(s1.as_pointer()),
                <LvalueRef<Const<S>>>::bind(s2.as_pointer()),
            )
        }) == 0)
    );
    return 0;
}
pub fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) })
        && ({ x.with(|__s| __s.b) } == { y.with(|__s| __s.b) });
}
pub fn operator_ne_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return !({
        operator_eq_0(
            ((x).clone()).bind_lvalue_const(),
            ((y).clone()).bind_lvalue_const(),
        )
    });
}
pub fn operator_lt_2(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) })
        || (({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) })
            && ({ x.with(|__s| __s.b) } < { y.with(|__s| __s.b) }));
}
pub fn compare_3(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> i32 {
    if ({
        operator_lt_2(
            ((x).clone()).bind_lvalue_const(),
            ((y).clone()).bind_lvalue_const(),
        )
    }) {
        return -1_i32;
    }
    if ({
        operator_lt_2(
            ((y).clone()).bind_lvalue_const(),
            ((x).clone()).bind_lvalue_const(),
        )
    }) {
        return 1;
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn second_of_0(p: LvalueRef<Const<CxxPair<f64, i32>>>) -> i32 {
    return (TupleElement::<1>::element(
        &((p.as_pointer()).clone()).bind_lvalue_const().as_pointer(),
    )
    .bind_lvalue_const()
    .read());
}
pub fn first_of_1(p: LvalueRef<Const<CxxPair<f64, i32>>>) -> f64 {
    return (TupleElement::<0>::element(
        &((p.as_pointer()).clone()).bind_lvalue_const().as_pointer(),
    )
    .bind_lvalue_const()
    .read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, (CxxPair<f64, i32>), |p| {
        <f64 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((p.clone()), first), 1.5_f64);
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((p.clone()), second), 2)
    });
    assert!(
        ((ForwardLvalue::forward_lvalue(
            TupleElement::<0>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue()
        )
        .read())
            == 1.5_f64)
    );
    assert!(
        ((ForwardLvalue::forward_lvalue(
            TupleElement::<1>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue()
        )
        .read())
            == 2)
    );
    assert!(
        (({ first_of_1(<LvalueRef<Const<CxxPair<f64, i32>>>>::bind(p.as_pointer()),) }) == 1.5_f64)
    );
    assert!((({ second_of_0(<LvalueRef<Const<CxxPair<f64, i32>>>>::bind(p.as_pointer()),) }) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

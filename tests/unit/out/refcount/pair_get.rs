extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn second_of_0(p: LvalueRef<Const<CxxPair<f64, i32>>>) -> i32 {
    let p = p.const_cast();
    return (TupleElement::<1>::element(
        &((p).clone()).bind_lvalue_const().as_pointer().const_cast(),
    )
    .read());
}
pub fn first_of_1(p: LvalueRef<Const<CxxPair<f64, i32>>>) -> f64 {
    let p = p.const_cast();
    return (TupleElement::<0>::element(
        &((p).clone()).bind_lvalue_const().as_pointer().const_cast(),
    )
    .read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<CxxPair<f64, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (1.5_f64),
        second: (2),
    }));
    assert!(
        ((TupleElement::<0>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).read())
            == 1.5_f64)
    );
    assert!(
        ((TupleElement::<1>::element(&(p.as_pointer()).bind_lvalue().as_pointer()).read()) == 2)
    );
    assert!((({ first_of_1(LvalueRef::bind(p.as_pointer()),) }) == 1.5_f64));
    assert!((({ second_of_0(LvalueRef::bind(p.as_pointer()),) }) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

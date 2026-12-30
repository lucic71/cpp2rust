extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    let mut p0: Ptr<i32> = (decay_copy(a.as_pointer().bind_lvalue()).offset(0));
    let mut p1: Ptr<i32> = (decay_copy(a.as_pointer().bind_lvalue()).offset(4));
    assert!((((p1).clone() - (p0).clone()) as i64 == 4_i64));
    assert!((((p0).clone() - (p1).clone()) as i64 == (-4_i32 as i64)));
    assert!((((p0).clone() - (p0).clone()) as i64 == 0_i64));
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([0; 3]),
        Box::<[_]>::from([0; 3]),
    ])));
    assert!(
        (((decay_copy(
            decay_copy(m.as_pointer().bind_lvalue())
                .offset(1)
                .bind_lvalue()
        )
        .offset(0))
            - (decay_copy(
                decay_copy(m.as_pointer().bind_lvalue())
                    .offset(1)
                    .bind_lvalue()
            )
            .offset(2))) as i64
            == (-2_i32 as i64))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

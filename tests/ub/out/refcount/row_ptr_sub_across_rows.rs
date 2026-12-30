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
    let rows: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    return (((decay_copy(
        decay_copy(rows.as_pointer().bind_lvalue())
            .offset(1)
            .bind_lvalue(),
    ) - ((decay_copy(
        decay_copy(rows.as_pointer().bind_lvalue())
            .offset(0)
            .bind_lvalue(),
    )
    .offset(0))
    .offset((2) as isize))) as i64) as i32);
}
pub fn __cpp2rust_init_globals() {}

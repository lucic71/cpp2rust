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
    object!(g, (Option<Value<Box<[i32]>>>), |g| (g.clone()).write(Some(
        Rc::new(RefCell::new(
            (0..(2_usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
        ))
    )));
    ((g.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer()
    .write(11);
    ((g.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((1_usize))
        .bind_lvalue())
    .as_pointer()
    .write(12);
    let mut g_ptr: Ptr<i32> = (g.as_pointer()).bind_lvalue_const().as_pointer().with(
        |__p: &Option<Value<Box<[i32]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        },
    );
    elem!(g_ptr, 0).write(13);
    elem!(g_ptr, 1).write(14);
    assert!(
        ((((g.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((0_usize))
            .bind_lvalue()
            .read())
            + ((g.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((1_usize))
                .bind_lvalue()
                .read()))
            == 27)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

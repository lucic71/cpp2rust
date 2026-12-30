extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(n: LvalueRef<Option<Value<i32>>>) {
    object!(m, (Option<Value<i32>>), |m| (m.clone())
        .write(Some(new_object::<i32, _, _>(20))));
    <Option<Value<i32>> as MoveAssignable>::move_assign(
        ((n.as_pointer()).clone()).bind_lvalue(),
        (((m.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(n, (Option<Value<i32>>), |n| (n.clone())
        .write(Some(new_object::<i32, _, _>(10))));
    ({ change_0(<LvalueRef<Option<Value<i32>>>>::bind(n.as_pointer())) });
    assert!(
        (((n.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 20)
    );
    object!(empty, (Option<Value<i32>>), |empty| (empty.clone())
        .write(None));
    assert!(
        ((empty.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.is_none()))
    );
    assert!(
        ((n.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.is_some()))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

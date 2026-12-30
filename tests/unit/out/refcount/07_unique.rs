extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(__return: Ptr<Option<Value<i32>>>, u: ParameterObject<Option<Value<i32>>>) {
    (((u.as_pointer()).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .write(10);
    (__return.clone()).write(
        ((u.as_pointer()).clone())
            .bind_rvalue()
            .as_pointer()
            .with_mut(Option::take),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(f, (Option<Value<i32>>), |f| (f.clone())
        .write(Some(new_object::<i32, _, _>(8))));
    ((f.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .write(9);
    let mut f_ptr1: Ptr<i32> = (f.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer());
    f_ptr1.write(10);
    let mut f_ptr2: Ptr<i32> = (((f.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer());
    f_ptr2.write(11);
    {
        temporary!(__tmp_0: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        <Option<Value<i32>> as MoveAssignable>::move_assign(
            (f.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(Some(new_object::<i32, _, _>(9)))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        <Option<Value<i32>> as MoveAssignable>::move_assign(
            (f.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                ({
                    temporary!(
                        __tmp_2,
                        (__tmp_2.as_pointer()).write(
                            (((f.as_pointer()).bind_lvalue()).as_pointer())
                                .bind_rvalue()
                                .as_pointer()
                                .with_mut(Option::take)
                        )
                    );
                    fn_0(
                        __tmp_1.as_pointer(),
                        ParameterObject::bind(__tmp_2.as_pointer()),
                    )
                })
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (((f.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 10)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

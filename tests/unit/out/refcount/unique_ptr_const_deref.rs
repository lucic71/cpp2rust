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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub val: Option<Value<i32>>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        (field_ptr!(this, val)).write(
            (field_ptr!(_a0, val))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, val)).write(None);
    }
}
pub fn read_val_0(mut h: Ptr<Holder>) -> i32 {
    return ((field_ptr!(h, val))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue()
        .read());
}
pub fn write_val_1(mut h: Ptr<Holder>, mut v: i32) {
    ((field_ptr!(h, val))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .write(v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, Holder::constructor_1());
    {
        temporary!(__tmp_0: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        <Option<Value<i32>> as MoveAssignable>::move_assign(
            (field_ptr!(h.as_pointer(), val)).bind_lvalue(),
            (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(Some(new_object::<i32, _, _>(10)))
            ))
            .bind_rvalue(),
        )
    };
    ({ write_val_1((h.as_pointer()), 42) });
    assert!((({ read_val_0((h.as_pointer()),) }) == 42));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

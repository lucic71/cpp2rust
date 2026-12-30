extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn All_0(arr: LvalueRef<Option<Value<Box<[i32]>>>>, mut N: i32, mut element: i32) {
    object!(all, (Option<Value<Box<[i32]>>>), |all| (all.clone()).write(
        Some(Rc::new(RefCell::new(
            (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
        )))
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                ((all.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .write(element);
            }
            i.prefix_inc();
        }
    }
    <Option<Value<Box<[i32]>>> as MoveAssignable>::move_assign(
        ((arr.as_pointer()).clone()).bind_lvalue(),
        (((all.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
}
pub fn Consume_1(arr: ParameterObject<Option<Value<Box<[i32]>>>>, mut N: i32) -> i32 {
    let mut sum: i32 = 0;
    let mut i: i32 = -1_i32;
    'loop_: while ((*i.prefix_inc()) < N) {
        sum += (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((i as usize))
            .bind_lvalue()
            .read());
    }
    return sum;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 10;
    object!(arr, (Option<Value<Box<[i32]>>>), |arr| (arr.clone()).write(
        Some(Rc::new(RefCell::new(
            (0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
        )))
    ));
    ({
        All_0(
            <LvalueRef<Option<Value<Box<[i32]>>>>>::bind(arr.as_pointer()),
            N,
            1,
        )
    });
    {
        temporary!(__tmp_0: Value<Option<Value<Box<[i32]>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write(
                        (((arr.as_pointer()).bind_lvalue()).as_pointer())
                            .bind_rvalue()
                            .as_pointer()
                            .with_mut(Option::take)
                    )
                );
                Consume_1(ParameterObject::bind(__tmp_0.as_pointer()), N)
            }) == 10)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}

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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(8)]
    pub x1: LvalueRef<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub x2: LvalueRef<i32>,
}
pub fn mkPair_0(x1: LvalueRef<i32>, x2: LvalueRef<i32>) -> Pair {
    return Pair {
        x1: ((x1).clone()).bind_lvalue(),
        x2: ((x2).clone()).bind_lvalue(),
    };
}
pub fn fill_1(arr: LvalueRef<Option<Value<Box<[Ptr<i32>]>>>>, n1: LvalueRef<i32>) {
    let n2: Value<i32> = Rc::new(RefCell::new((n1.read())));
    let pair: Value<Pair> = Rc::new(RefCell::new(
        ({
            mkPair_0(
                ((n1).clone()).bind_lvalue(),
                <LvalueRef<i32>>::bind(n2.as_pointer()),
            )
        }),
    ));
    (((arr.as_pointer()).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Ptr<i32>]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer()
    .write(({ (*pair.borrow()).x1.as_pointer() }).clone());
    (((arr.as_pointer()).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Ptr<i32>]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((1_usize))
        .bind_lvalue())
    .as_pointer()
    .write(({ (*pair.borrow()).x2.as_pointer() }).clone());
}
pub fn any_2(arr: LvalueRef<Option<Value<Box<[Ptr<i32>]>>>>, n1: LvalueRef<i32>) -> bool {
    let mut out: bool = false;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { (n1.read()) }) {
            'for_body: {
                out = (out)
                    || (((((arr.as_pointer()).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[Ptr<i32>]>>>| match __p {
                            None => Ptr::null(),
                            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                        })
                        .offset((i as usize))
                        .bind_lvalue()
                        .read())
                    .read())
                        == 0);
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(2));
    object!(arr, (Option<Value<Box<[Ptr<i32>]>>>), |arr| (arr.clone())
        .write(Some(Rc::new(RefCell::new(
            (0..({ ((*n.borrow()) as usize) }))
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[_]>>(),
        )))));
    ({
        fill_1(
            <LvalueRef<Option<Value<Box<[Ptr<i32>]>>>>>::bind(arr.as_pointer()),
            <LvalueRef<i32>>::bind(n.as_pointer()),
        )
    });
    return (({
        any_2(
            <LvalueRef<Option<Value<Box<[Ptr<i32>]>>>>>::bind(arr.as_pointer()),
            <LvalueRef<i32>>::bind(n.as_pointer()),
        )
    }) as i32);
}
pub fn __cpp2rust_init_globals() {}

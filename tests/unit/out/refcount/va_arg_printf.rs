extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn logf_impl_0(mut fmt: Ptr<i8>, ap: Ptr<VaArg>) -> i32 {
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(ap));
    return ({ (*ap.borrow_mut()).arg::<i32>() } + { (*ap.borrow_mut()).arg::<i32>() });
}
pub fn logf_1(fmt: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let fmt: Value<Ptr<i8>> = Rc::new(RefCell::new(fmt));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut result: i32 =
        ({ logf_impl_0({ (*fmt.borrow()).clone() }, { (*ap.borrow()).clone() }) });
    return result;
}
pub fn lenf_2(fmt: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let fmt: Value<Ptr<i8>> = Rc::new(RefCell::new(fmt));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut s: Ptr<i8> = (*ap.borrow_mut()).arg::<Ptr<i8>>();
    let mut result: i32 = ((((s).clone()).to_c_string_iterator().count()) as i32);
    return result;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut dummy: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"dummy").bind_lvalue());
    assert!(
        (({
            logf_1(
                decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello %d %d").bind_lvalue()),
                Box::new([
                    (10).into(),
                    (((dummy).clone()).to_c_string_iterator().count()).into(),
                ]),
            )
        }) == 15)
    );
    assert!(
        (({
            logf_1(
                decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x %d %d").bind_lvalue()),
                Box::new([(1).into(), (2).into()]),
            )
        }) == 3)
    );
    assert!(
        (({
            lenf_2(
                decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"%s").bind_lvalue()),
                Box::new([((dummy).clone()).into()]),
            )
        }) == 5)
    );
    assert!(
        (({
            lenf_2(
                decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"%s").bind_lvalue()),
                Box::new([(if (((elem!(dummy, 0).read()) as i32) != 0) {
                    (dummy).clone()
                } else {
                    decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"").bind_lvalue())
                })
                .into()]),
            )
        }) == 5)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

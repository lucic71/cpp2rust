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
    let a: Value<i32> = Rc::new(RefCell::new(10));
    let b: Value<i32> = Rc::new(RefCell::new(20));
    let pa: Value<Ptr<i32>> = Rc::new(RefCell::new((a.as_pointer())));
    let pb: Value<Ptr<i32>> = Rc::new(RefCell::new((b.as_pointer())));
    let mut ppa: Ptr<Ptr<i32>> = (pa.as_pointer());
    let mut ppb: Ptr<Ptr<i32>> = (pb.as_pointer());
    let mut r1: i32 = ({
        let __a = (ppa.read()).bind_lvalue_const().as_pointer();
        let __b = (ppb.read()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __a.clone().bind_lvalue_const(),
            __b.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r2: i32 = ({
        let __a = (ppa.read()).bind_lvalue_const().as_pointer();
        let __b = (ppb.read()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __b.clone().bind_lvalue_const(),
            __a.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    assert!(((r1 + r2) == 30));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([2, 1])));
    let low: Value<Ptr<i32>> = Rc::new(RefCell::new(
        (decay_copy(values.as_pointer().bind_lvalue()).offset(0)),
    ));
    let high: Value<Ptr<i32>> = Rc::new(RefCell::new(
        (decay_copy(values.as_pointer().bind_lvalue()).offset(1)),
    ));
    assert!(
        ({
            ({
                ({
                    let __a = (low.as_pointer()).bind_lvalue_const().as_pointer();
                    let __b = (high.as_pointer()).bind_lvalue_const().as_pointer();
                    if LessThanComparable::is_less(
                        __b.clone().bind_lvalue_const(),
                        __a.clone().bind_lvalue_const(),
                    ) {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                }
                .read())
            } == { (*low.borrow()).clone() })
        })
    );
    assert!(
        ({
            ({
                ({
                    let __a = (high.as_pointer()).bind_lvalue_const().as_pointer();
                    let __b = (low.as_pointer()).bind_lvalue_const().as_pointer();
                    if LessThanComparable::is_less(
                        __b.clone().bind_lvalue_const(),
                        __a.clone().bind_lvalue_const(),
                    ) {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                }
                .read())
            } == { (*low.borrow()).clone() })
        })
    );
    assert!(
        ({
            ({
                ({
                    let __a = (low.as_pointer()).bind_lvalue_const().as_pointer();
                    let __b = (high.as_pointer()).bind_lvalue_const().as_pointer();
                    if LessThanComparable::is_less(
                        __a.clone().bind_lvalue_const(),
                        __b.clone().bind_lvalue_const(),
                    ) {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                }
                .read())
            } == { (*high.borrow()).clone() })
        })
    );
    assert!(
        ({
            ({
                ({
                    let __a = (high.as_pointer()).bind_lvalue_const().as_pointer();
                    let __b = (low.as_pointer()).bind_lvalue_const().as_pointer();
                    if LessThanComparable::is_less(
                        __a.clone().bind_lvalue_const(),
                        __b.clone().bind_lvalue_const(),
                    ) {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                }
                .read())
            } == { (*high.borrow()).clone() })
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

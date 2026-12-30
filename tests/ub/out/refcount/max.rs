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
    let a: LvalueRef<Const<i32>> = ({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
            ({
                let __a = (__tmp_0.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (__tmp_1.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __b.clone().bind_lvalue_const(),
                    __a.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer()
        })
    })
    .bind_lvalue_const();
    let b: LvalueRef<Const<i32>> = ({
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_3 = Rc::new(RefCell::new(2)));
            ({
                let __a = (__tmp_2.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (__tmp_3.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer()
        })
    })
    .bind_lvalue_const();
    return (({ (a.read()) } == { (b.read()) }) as i32);
}
pub fn __cpp2rust_init_globals() {}

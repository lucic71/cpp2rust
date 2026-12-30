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
    object!(a, (Map<i32, CxxPair<i32, i32>>), |a| (a.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
            ({
                let __map = (a.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_0.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(10)
    };
    object!(
        b,
        (Map<i32, CxxPair<i32, i32>>),
        |b| Constructor::construct((b.clone()), ((a.as_pointer()).bind_lvalue_const(),))
    );
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_1 = Rc::new(RefCell::new(1)));
            ({
                let __map = (b.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_1.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(20)
    };
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(1)));
                (({
                    let __map = (a.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_2.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 10)
        )
    };
    object!(x, (Map<i32, CxxPair<i32, i32>>), |x| (x.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_3 = Rc::new(RefCell::new(2)));
            ({
                let __map = (x.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_3.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(3)
    };
    object!(
        y,
        (Map<i32, CxxPair<i32, i32>>),
        |y| Constructor::construct((y.clone()), ((x.as_pointer()).bind_lvalue_const(),))
    );
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4 = Rc::new(RefCell::new(2)));
            ({
                let __map = (y.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_4.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(4)
    };
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(2)));
                (({
                    let __map = (x.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_5.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 3)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(m, (Map<i32, (Value<i32>, Value<Vec<i8>>)>), |m| (m.clone())
        .write(Map::new()));
    let key: Value<i32> = Rc::new(RefCell::new(1));
    assert!(
        ((({
            let __map = (m.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || vec![0]))
        })
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| __v.len() - 1)
            == 0_usize)
    );
    assert!(
        ((((({
            let __map = (m.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || vec![0]))
        })
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .decay()
        .read()) as i32)
            == (('\0' as i8) as i32))
    );
    assert!(
        ((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 1_usize)
    );
}
pub fn test_1() {
    object!(m, (Map<i32, (Value<i32>, Value<Vec<i8>>)>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_0.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || vec![0]))
                })
                .as_pointer()
            })
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
                == 0_usize)
        )
    };
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((({
                temporary!(__tmp_1 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_1.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || vec![0]))
                })
                .as_pointer()
            })
            .bind_lvalue_const()
            .as_pointer()
            .decay()
            .read()) as i32)
                == (('\0' as i8) as i32))
        )
    };
    assert!(
        ((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 1_usize)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

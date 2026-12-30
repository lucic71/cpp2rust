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
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let __decomp_0: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from(
        std::array::from_fn::<_, 3, _>(|__i: usize| (*arr.borrow())[(__i) as usize]),
    )));
    (*__decomp_0.borrow_mut())[(0) as usize] = 10;
    assert!(({ ((*__decomp_0.borrow())[(0) as usize] == 10) }));
    assert!(({ ((*__decomp_0.borrow())[(1) as usize] == 2) }));
    assert!(({ ((*__decomp_0.borrow())[(2) as usize] == 3) }));
    assert!(({ ((*arr.borrow())[(0) as usize] == 1) }));
    let __decomp_1: Ptr<Box<[i32]>> = arr.as_pointer();
    elem!(decay_copy((__decomp_1).clone().bind_lvalue()), 0).write(7);
    {
        let __rhs = (elem!(decay_copy((__decomp_1).clone().bind_lvalue()), 1).read());
        elem!(decay_copy((__decomp_1).clone().bind_lvalue()), 2).with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(({ ((*arr.borrow())[(0) as usize] == 7) }));
    assert!(({ ((*arr.borrow())[(2) as usize] == 5) }));
    let std_arr: Value<CxxArray<i32, 3>> = {
        temporary!(__tmp_0: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(__tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6,])))))
                .bind_rvalue()
                .as_pointer()
                .with_mut(std::mem::take),
        }))
    };
    let mut last: i32 = (CxxArray::data(&(std_arr.as_pointer()).bind_lvalue().as_pointer())
        .offset(2)
        .bind_lvalue()
        .read());
    (CxxArray::data(&(std_arr.as_pointer()).bind_lvalue().as_pointer())
        .offset(0)
        .bind_lvalue())
    .as_pointer()
    .write(8);
    let __decomp_2: LvalueRef<CxxArray<i32, 3>> =
        <LvalueRef<CxxArray<i32, 3>>>::bind(std_arr.as_pointer());
    let p: LvalueRef<i32> = ((CxxArray::data(
        &((__decomp_2.as_pointer()).clone())
            .bind_lvalue()
            .as_pointer(),
    )
    .offset(0)
    .bind_lvalue())
    .clone())
    .bind_lvalue();
    let q: LvalueRef<i32> = ((CxxArray::data(
        &((__decomp_2.as_pointer()).clone())
            .bind_lvalue()
            .as_pointer(),
    )
    .offset(1)
    .bind_lvalue())
    .clone())
    .bind_lvalue();
    let r: LvalueRef<i32> = ((CxxArray::data(
        &((__decomp_2.as_pointer()).clone())
            .bind_lvalue()
            .as_pointer(),
    )
    .offset(2)
    .bind_lvalue())
    .clone())
    .bind_lvalue();
    {
        q.with_mut(|__v| *__v = *__v + 10)
    };
    assert!((last == 6));
    assert!(
        ((CxxArray::data(&(std_arr.as_pointer()).bind_lvalue().as_pointer())
            .offset((0_usize))
            .bind_lvalue()
            .read())
            == 8)
    );
    assert!(
        ((CxxArray::data(&(std_arr.as_pointer()).bind_lvalue().as_pointer())
            .offset((1_usize))
            .bind_lvalue()
            .read())
            == 15)
    );
    assert!(((r.read()) == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn second_row_0() -> Ptr<i32> {
    object!(rows, (CxxVector<CxxVector<i32>>), |rows| {
        temporary!(__tmp_0: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::construct(
            (rows.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                decay_copy(
                    (temporary!(__tmp_0, {
                        Constructor::construct(
                            (decay_copy(__tmp_0.as_pointer().bind_lvalue()).offset(0)),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                decay_copy(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3]))))
                                        .as_pointer())
                                    .bind_lvalue_const(),
                                ),
                                3,
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),),
                        );
                        Constructor::construct(
                            (decay_copy(__tmp_0.as_pointer().bind_lvalue()).offset(1)),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                decay_copy(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6]))))
                                        .as_pointer())
                                    .bind_lvalue_const(),
                                ),
                                3,
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),),
                        );
                    }))
                    .bind_lvalue_const(),
                ),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    return CxxVector::data(
        ((CxxVector::element((rows.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<i32> = ({ second_row_0() });
    return (elem!(p, 0).read());
}
pub fn __cpp2rust_init_globals() {}

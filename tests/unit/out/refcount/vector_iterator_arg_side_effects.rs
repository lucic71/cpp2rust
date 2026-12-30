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
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it.clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue());
    object!(r, (RandomAccessIterator<i32>), |r| {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (r.clone()).write(CxxVector::erase(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    ((temporary!(
                        __tmp_1,
                        PostfixIncrement::postfix_increment(
                            (__tmp_1.as_pointer()),
                            (it.as_pointer()).bind_lvalue()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        ))
    });
    assert!(((Indirection::indirection((r.as_pointer()).bind_lvalue_const()).read()) == 3));
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    object!(it2, (RandomAccessIterator<i32>), |it2| (it2.clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (r.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(CxxVector::insert_rvalue(
                    (v.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_3,
                        Constructor::construct(
                            (__tmp_3.as_pointer()),
                            ((temporary!(
                                __tmp_4,
                                PostfixIncrement::postfix_increment(
                                    (__tmp_4.as_pointer()),
                                    (it2.as_pointer()).bind_lvalue()
                                )
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    ((Rc::new(RefCell::new(9))).as_pointer()).bind_rvalue()
                ))
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        ((((Indirection::indirection((r.as_pointer()).bind_lvalue_const()).read()) == 9)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 9))
            && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize))
    );
    let c: LvalueRef<Const<CxxVector<i32>>> =
        <LvalueRef<Const<CxxVector<i32>>>>::bind(v.as_pointer());
    let mut i: i32 = 1;
    assert!(
        (((CxxVector::at_const(
            ((c.as_pointer()).clone()).bind_lvalue_const(),
            (i.postfix_inc() as usize)
        )
        .read())
            == 1)
            && (i == 2))
    );
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([10, 20, 30, 40,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(a, (RandomAccessIterator<i32>), |a| (a.clone())
        .write(CxxVector::end((w.as_pointer()).bind_lvalue())));
    let ra: LvalueRef<RandomAccessIterator<i32>> = <LvalueRef<RandomAccessIterator<i32>>>::bind(
        ((SubtractionAssignment::subtraction_assignment(
            (a.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(3_isize))).as_pointer())
                .bind_parameter_object()
                .as_pointer()
                .bind_lvalue_const(),
        ))
        .as_pointer()),
    );
    assert!(
        (({ (ra.as_pointer()).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const()).read()) == 20))
    );
    let rb: LvalueRef<RandomAccessIterator<i32>> =
        ((PrefixIncrement::prefix_increment((a.as_pointer()).bind_lvalue())).clone()).bind_lvalue();
    assert!(
        (({ (rb.as_pointer()).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const()).read()) == 30))
    );
    let rc: LvalueRef<RandomAccessIterator<i32>> =
        ((PrefixDecrement::prefix_decrement((a.as_pointer()).bind_lvalue())).clone()).bind_lvalue();
    assert!(
        (({ (rc.as_pointer()).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const()).read()) == 20))
    );
    let rd: LvalueRef<RandomAccessIterator<i32>> = <LvalueRef<RandomAccessIterator<i32>>>::bind(
        ((AdditionAssignment::addition_assignment(
            (a.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(2_isize))).as_pointer())
                .bind_parameter_object()
                .as_pointer()
                .bind_lvalue_const(),
        ))
        .as_pointer()),
    );
    assert!(
        (({ (rd.as_pointer()).clone() } == { (a.as_pointer()) })
            && ((Indirection::indirection((a.as_pointer()).bind_lvalue_const()).read()) == 40))
    );
    object!(b, (RandomAccessIterator<i32>), |b| (b.clone())
        .write(CxxVector::begin((w.as_pointer()).bind_lvalue())));
    let mut x: i32 = (Indirection::indirection(
        ((PrefixIncrement::prefix_increment((b.as_pointer()).bind_lvalue())).as_pointer())
            .bind_lvalue_const(),
    )
    .read());
    assert!((x == 20));
    object!(k, (RandomAccessIterator<i32>), |k| Constructor::construct(
        (k.clone()),
        (
            ((PrefixIncrement::prefix_increment((b.as_pointer()).bind_lvalue())).as_pointer())
                .bind_lvalue_const(),
        )
    ));
    PrefixIncrement::prefix_increment((k.as_pointer()).bind_lvalue());
    assert!(
        (((Indirection::indirection((k.as_pointer()).bind_lvalue_const()).read()) == 40)
            && ((Indirection::indirection((b.as_pointer()).bind_lvalue_const()).read()) == 30))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3, 4,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            4
        )))
            .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue());
    object!(r, (RandomAccessIterator<i32>), |r| {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (r).write(CxxVector::erase(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (&raw mut __tmp_0),
                    ((temporary!(
                        __tmp_1,
                        PostfixIncrement::postfix_increment(
                            (&raw mut __tmp_1),
                            (&mut it).bind_lvalue()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        ))
    });
    assert!(((Indirection::indirection((&mut r).bind_lvalue_const()).read()) == (3)));
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    object!(it2, (RandomAccessIterator<i32>), |it2| (it2)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut r).bind_lvalue(),
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::insert_rvalue(
                    (&mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_3,
                        Constructor::construct(
                            (&raw mut __tmp_3),
                            ((temporary!(
                                __tmp_4,
                                PostfixIncrement::postfix_increment(
                                    (&raw mut __tmp_4),
                                    (&mut it2).bind_lvalue()
                                )
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (9)).bind_rvalue()
                ))
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        ((((Indirection::indirection((&mut r).bind_lvalue_const()).read()) == (9))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (9)))
            && ((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize)))
    );
    let c: LvalueRef<Const<CxxVector<i32>>> = <LvalueRef<Const<CxxVector<i32>>>>::bind(&v);
    let mut i: i32 = 1;
    assert!(
        (((CxxVector::at_const(
            (c.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),
            (i.postfix_inc() as usize)
        )
        .read())
            == (1))
            && ((i) == (2)))
    );
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        ((&mut (CxxInitializerList::new(
            (&mut ([10, 20, 30, 40,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            4
        )))
            .bind_parameter_object(),)
    ));
    object!(a, (RandomAccessIterator<i32>), |a| (a)
        .write(CxxVector::end((&mut w).bind_lvalue())));
    let mut ra: LvalueRef<RandomAccessIterator<i32>> = <LvalueRef<RandomAccessIterator<i32>>>::bind(
        &mut (*((SubtractionAssignment::subtraction_assignment(
            (&mut a).bind_lvalue(),
            (&mut (3_isize))
                .bind_parameter_object()
                .as_ptr()
                .bind_lvalue_const(),
        ))
        .as_ptr() as *mut RandomAccessIterator<i32>)),
    );
    assert!(
        (((ra.as_ptr() as *mut RandomAccessIterator<i32>)
            == (&mut a as *mut RandomAccessIterator<i32>))
            && ((Indirection::indirection((&mut a).bind_lvalue_const()).read()) == (20)))
    );
    let mut rb: LvalueRef<RandomAccessIterator<i32>> = <LvalueRef<RandomAccessIterator<i32>>>::bind(
        &mut (*((PrefixIncrement::prefix_increment((&mut a).bind_lvalue())).as_ptr()
            as *mut RandomAccessIterator<i32>)),
    );
    assert!(
        (((rb.as_ptr() as *mut RandomAccessIterator<i32>)
            == (&mut a as *mut RandomAccessIterator<i32>))
            && ((Indirection::indirection((&mut a).bind_lvalue_const()).read()) == (30)))
    );
    let mut rc: LvalueRef<RandomAccessIterator<i32>> = <LvalueRef<RandomAccessIterator<i32>>>::bind(
        &mut (*((PrefixDecrement::prefix_decrement((&mut a).bind_lvalue())).as_ptr()
            as *mut RandomAccessIterator<i32>)),
    );
    assert!(
        (((rc.as_ptr() as *mut RandomAccessIterator<i32>)
            == (&mut a as *mut RandomAccessIterator<i32>))
            && ((Indirection::indirection((&mut a).bind_lvalue_const()).read()) == (20)))
    );
    let mut rd: LvalueRef<RandomAccessIterator<i32>> = <LvalueRef<RandomAccessIterator<i32>>>::bind(
        &mut (*((AdditionAssignment::addition_assignment(
            (&mut a).bind_lvalue(),
            (&mut (2_isize))
                .bind_parameter_object()
                .as_ptr()
                .bind_lvalue_const(),
        ))
        .as_ptr() as *mut RandomAccessIterator<i32>)),
    );
    assert!(
        (((rd.as_ptr() as *mut RandomAccessIterator<i32>)
            == (&mut a as *mut RandomAccessIterator<i32>))
            && ((Indirection::indirection((&mut a).bind_lvalue_const()).read()) == (40)))
    );
    object!(b, (RandomAccessIterator<i32>), |b| (b)
        .write(CxxVector::begin((&mut w).bind_lvalue())));
    let mut x: i32 = (Indirection::indirection(
        ((PrefixIncrement::prefix_increment((&mut b).bind_lvalue())).as_ptr()
            as *mut RandomAccessIterator<i32>)
            .bind_lvalue_const(),
    )
    .read());
    assert!(((x) == (20)));
    object!(k, (RandomAccessIterator<i32>), |k| Constructor::construct(
        (k),
        (
            ((PrefixIncrement::prefix_increment((&mut b).bind_lvalue())).as_ptr()
                as *mut RandomAccessIterator<i32>)
                .bind_lvalue_const(),
        )
    ));
    PrefixIncrement::prefix_increment((&mut k).bind_lvalue());
    assert!(
        (((Indirection::indirection((&mut k).bind_lvalue_const()).read()) == (40))
            && ((Indirection::indirection((&mut b).bind_lvalue_const()).read()) == (30)))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

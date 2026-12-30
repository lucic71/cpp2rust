#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    object!(source, (CxxPair<Option<Box<i32>>, i32>), |source| {
        temporary!(__tmp_0: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            <Option<Box<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).first,
                (<RvalueRef<Option<Box<i32>>>>::bind(temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0)
                        .write(Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))))
                )),),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(source)).second, 2)
        }
    });
    object!(target, (CxxPair<Option<Box<i32>>, i32>), |target| {
        Constructor::construct(
            (target),
            (
                (((&mut source).bind_lvalue()).as_ptr() as *mut CxxPair<Option<Box<i32>>, i32>)
                    .bind_rvalue(),
            ),
        )
    });
    assert!(
        (((*(&mut target.first).bind_lvalue_const().as_const_ptr())
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue()
            .read())
            == (1))
    );
    assert!(((target.second) == (2)));
    assert!(((*(&mut source.first).bind_lvalue_const().as_const_ptr()).is_none()));
    assert!(((source.second) == (2)));
}
pub unsafe fn test_1() {
    object!(owner, (Option<Box<i32>>), |owner| (owner).write(Some(
        Box::from_raw((Box::leak(Box::new(3)) as *mut i32))
    )));
    object!(moved, (CxxPair<Option<Box<i32>>, i32>), |moved| {
        <Option<Box<i32>> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(moved)).first,
            (((&mut owner).bind_lvalue()).bind_rvalue(),),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(moved)).second, 1)
    });
    assert!(
        (((*(&mut owner).bind_lvalue_const().as_const_ptr().cast_mut())
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
    assert!(
        (((*(&mut moved.first).bind_lvalue_const().as_const_ptr())
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue()
            .read())
            == (3))
    );
    assert!(((moved.second) == (1)));
    object!(text, (Vec<libc::c_char>), |text| (text).write(
        std::slice::from_raw_parts(
            (c"abc".as_ptr()),
            (0..)
                .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    object!(
        moved_text,
        (CxxPair<Vec<libc::c_char>, i32>),
        |moved_text| {
            <Vec<libc::c_char> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(moved_text)).first,
                (((&mut text).bind_lvalue()).bind_rvalue(),),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(moved_text)).second, 2)
        }
    );
    assert!(
        (*(&mut moved_text.first).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"abc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    object!(values, (CxxVector<i32>), |values| Constructor::construct(
        (values),
        ((2_usize), (&mut (7)).bind_lvalue_const())
    ));
    object!(copied, (CxxPair<CxxVector<i32>, i32>), |copied| {
        <CxxVector<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(copied)).first,
            (((&values).bind_lvalue_const()).bind_rvalue_const(),),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(copied)).second, 3)
    });
    assert!(((CxxVector::size((&values).bind_lvalue_const())) == (2_usize)));
    assert!(
        (((CxxVector::size((&mut copied.first).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut copied.first).bind_lvalue(), (1_usize)).read()) == (7)))
    );
    let mut referent: i32 = 5;
    object!(
        bound,
        (CxxPair<LvalueRef<Const<i32>>, libc::c_char>),
        |bound| {
            <LvalueRef<Const<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(bound)).first,
                (&mut referent).bind_lvalue(),
            );
            <libc::c_char as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(bound)).second,
                ('c' as libc::c_char),
            )
        }
    );
    referent = 6;
    assert!(((*bound.first) == (6)));
    assert!(((bound.first.as_ptr() as *const i32) == ((&mut referent as *mut i32).cast_const())));
    assert!(((bound.second as i32) == (('c' as libc::c_char) as i32)));
}
pub unsafe fn test_2() {
    object!(source, (CxxPair<i32, Option<Box<i32>>>), |source| {
        temporary!(__tmp_1: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(source)).first, 0);
            <Option<Box<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).second,
                (<RvalueRef<Option<Box<i32>>>>::bind(temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1)
                        .write(Some(Box::from_raw((Box::leak(Box::new(81)) as *mut i32))))
                )),),
            )
        }
    });
    let mut original: *mut i32 = (*(&mut source.second)
        .bind_lvalue_const()
        .as_const_ptr()
        .cast_mut())
    .as_deref_mut()
    .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    object!(converted, (CxxPair<i64, Option<Box<i32>>>), |converted| {
        Constructor::construct(
            (converted),
            (
                (((&mut source).bind_lvalue()).as_ptr() as *mut CxxPair<i32, Option<Box<i32>>>)
                    .bind_rvalue(),
            ),
        )
    });
    assert!(((converted.first) == (0_i64)));
    assert!(
        (((*(&mut converted.second)
            .bind_lvalue_const()
            .as_const_ptr()
            .cast_mut())
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        (((*(&mut converted.second).bind_lvalue_const().as_const_ptr())
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue()
            .read())
            == (81))
    );
    assert!(
        (((*(&mut source.second)
            .bind_lvalue_const()
            .as_const_ptr()
            .cast_mut())
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
}
pub unsafe fn test_3() {
    object!(source, (CxxPair<i32, Option<Box<i32>>>), |source| {
        temporary!(__tmp_2: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(source)).first, 4);
            <Option<Box<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).second,
                (<RvalueRef<Option<Box<i32>>>>::bind(temporary!(
                    __tmp_2,
                    (&raw mut __tmp_2)
                        .write(Some(Box::from_raw((Box::leak(Box::new(9)) as *mut i32))))
                )),),
            )
        }
    });
    let mut original: *mut i32 = (*(&mut source.second)
        .bind_lvalue_const()
        .as_const_ptr()
        .cast_mut())
    .as_deref_mut()
    .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    object!(target, (CxxPair<i64, Option<Box<i32>>>), |target| {
        Constructor::construct((target), ())
    });
    AssignableFrom::assign_from(
        (&mut target).bind_lvalue(),
        (((&mut source).bind_lvalue()).as_ptr() as *mut CxxPair<i32, Option<Box<i32>>>)
            .bind_rvalue(),
    );
    assert!(((target.first) == (4_i64)));
    assert!(
        (((*(&mut target.second)
            .bind_lvalue_const()
            .as_const_ptr()
            .cast_mut())
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        (((*(&mut target.second).bind_lvalue_const().as_const_ptr())
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue()
            .read())
            == (9))
    );
    assert!(
        (((*(&mut source.second)
            .bind_lvalue_const()
            .as_const_ptr()
            .cast_mut())
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
}
pub unsafe fn test_4() {
    object!(a, (CxxPair<i32, i32>), |a| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(a)).first, 1);
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(a)).second, 2)
    });
    object!(b, (CxxPair<i32, i32>), |b| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(b)).first, 1);
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(b)).second, 3)
    });
    object!(c, (CxxPair<i32, i32>), |c| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(c)).first, 2);
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(c)).second, 0)
    });
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))
    );
    assert!(
        (!(NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut b).bind_lvalue_const(), (&mut c).bind_lvalue_const()))
    );
    assert!(
        (!LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut a).bind_lvalue_const()))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (&mut b).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less((&mut b).bind_lvalue_const(), (&mut c).bind_lvalue_const()))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (!LessThanComparable::is_less((&mut c).bind_lvalue_const(), (&mut a).bind_lvalue_const()))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    let mut ordered: bool =
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
            && (LessThanComparable::is_less(
                (&mut b).bind_lvalue_const(),
                (&mut c).bind_lvalue_const(),
            ));
    assert!((ordered));
}
pub unsafe fn test_5() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_x)).first,
            (&mut x).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_x)).second, 0)
    });
    object!(to_y, (CxxPair<LvalueRef<i32>, i32>), |to_y| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_y)).first,
            (&mut y).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_y)).second, 5)
    });
    CopyAssignable::copy_assign((&mut to_x).bind_lvalue(), (&mut to_y).bind_lvalue_const());
    assert!(((x) == (2)));
    assert!(((to_x.first.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    assert!(((to_x.second) == (5)));
    y = 9;
    assert!(((*to_x.first) == (2)));
    let mut u: i32 = 1;
    let mut v: i32 = 2;
    object!(at_u, (CxxPair<*mut i32, i32>), |at_u| {
        <*mut i32 as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(at_u)).first,
            (&mut u as *mut i32),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(at_u)).second, 0)
    });
    object!(at_v, (CxxPair<*mut i32, i32>), |at_v| {
        <*mut i32 as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(at_v)).first,
            (&mut v as *mut i32),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(at_v)).second, 5)
    });
    CopyAssignable::copy_assign((&mut at_u).bind_lvalue(), (&mut at_v).bind_lvalue_const());
    assert!(((u) == (1)));
    assert!(((at_u.first) == (&mut v as *mut i32)));
}
pub unsafe fn test_6() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_x)).first,
            (&mut x).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_x)).second, 0)
    });
    object!(to_y, (CxxPair<LvalueRef<i32>, i32>), |to_y| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_y)).first,
            (&mut y).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_y)).second, 5)
    });
    MoveAssignable::move_assign(
        (&mut to_x).bind_lvalue(),
        (((&mut to_y).bind_lvalue()).as_ptr() as *mut CxxPair<LvalueRef<i32>, i32>).bind_rvalue(),
    );
    assert!(((x) == (2)));
    assert!(((y) == (2)));
    assert!(((to_x.first.as_ptr() as *mut i32) == (&mut x as *mut i32)));
}
pub unsafe fn test_7() {
    let mut x: i32 = 4;
    let mut y: i32 = 4;
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_x)).first,
            (&mut x).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_x)).second, 0)
    });
    object!(to_y, (CxxPair<LvalueRef<i32>, i32>), |to_y| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_y)).first,
            (&mut y).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_y)).second, 0)
    });
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut to_x).bind_lvalue_const(),
            (&mut to_y).bind_lvalue_const()
        ))
    );
    y = 5;
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut to_x).bind_lvalue_const(),
            (&mut to_y).bind_lvalue_const()
        ))
    );
}
pub unsafe fn test_8() {
    let mut x: i32 = 1;
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_x)).first,
            (&mut x).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_x)).second, 0)
    });
    (*((ForwardLvalue::forward_lvalue(
        TupleElement::<0>::element((&mut to_x).bind_lvalue().as_ptr()).bind_lvalue(),
    ))
    .as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    (*((ForwardLvalue::forward_lvalue(
        TupleElement::<1>::element((&mut to_x).bind_lvalue().as_ptr()).bind_lvalue(),
    ))
    .as_ptr() as *mut i32)) = 3;
    assert!(((to_x.second) == (3)));
}
pub unsafe fn test_9() {
    let mut x: i32 = 1;
    object!(
        read_only,
        (CxxPair<LvalueRef<Const<i32>>, i32>),
        |read_only| {
            <LvalueRef<Const<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(read_only)).first,
                (&mut x).bind_lvalue(),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(read_only)).second, 0)
        }
    );
    x = 5;
    assert!(((*read_only.first) == (5)));
    assert!(((read_only.first.as_ptr() as *const i32) == ((&mut x as *mut i32).cast_const())));
}
pub unsafe fn test_10() {
    let mut x: i32 = 2;
    object!(owned, (CxxPair<RvalueRef<i32>, i32>), |owned| {
        <RvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(owned)).first,
            (((&mut x).bind_lvalue()).as_ptr() as *mut i32).bind_rvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(owned)).second, 0)
    });
    (*owned.first) = 7;
    assert!(((x) == (7)));
    assert!(((owned.first.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    object!(to_a, (CxxPair<RvalueRef<i32>, i32>), |to_a| {
        <RvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_a)).first,
            (((&mut a).bind_lvalue()).as_ptr() as *mut i32).bind_rvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_a)).second, 0)
    });
    object!(to_b, (CxxPair<RvalueRef<i32>, i32>), |to_b| {
        <RvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(to_b)).first,
            (((&mut b).bind_lvalue()).as_ptr() as *mut i32).bind_rvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(to_b)).second, 0)
    });
    MoveAssignable::move_assign(
        (&mut to_a).bind_lvalue(),
        (((&mut to_b).bind_lvalue()).as_ptr() as *mut CxxPair<RvalueRef<i32>, i32>).bind_rvalue(),
    );
    assert!(((a) == (2)));
    assert!(((to_a.first.as_ptr() as *mut i32) == (&mut a as *mut i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    test_4();
    test_5();
    test_6();
    test_7();
    test_8();
    test_9();
    test_10();
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Option<Box<i32>>>,), OrphanRuleMarker> for Option<Box<i32>> {
    unsafe fn construct_from(mut p: *mut Option<Box<i32>>, __args: (RvalueRef<Option<Box<i32>>>,)) {
        let (mut args,) = __args;
        &({
            let __p: *mut Option<Box<i32>> = ((p as *const ::libc::c_void).cast_mut()).cast();
            (__p).write(
                (*(args.as_ptr() as *mut Option<Box<i32>>)
                    .bind_rvalue()
                    .as_ptr())
                .take(),
            );
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Vec<libc::c_char>>,), OrphanRuleMarker> for Vec<libc::c_char> {
    unsafe fn construct_from(
        mut p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (mut args,) = __args;
        &({
            let __p: *mut Vec<libc::c_char> = ((p as *const ::libc::c_void).cast_mut()).cast();
            (__p).write(std::mem::replace(
                &mut *(args.as_ptr() as *mut Vec<libc::c_char>)
                    .bind_rvalue()
                    .as_ptr(),
                vec![0],
            ));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Const<CxxVector<i32>>>,), OrphanRuleMarker> for CxxVector<i32> {
    unsafe fn construct_from(
        mut p: *mut CxxVector<i32>,
        __args: (RvalueRef<Const<CxxVector<i32>>>,),
    ) {
        let (args,) = __args;
        &({
            let __p: *mut CxxVector<i32> = ((p as *const ::libc::c_void).cast_mut()).cast();
            Constructor::construct(
                (__p),
                ((args.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),),
            );
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

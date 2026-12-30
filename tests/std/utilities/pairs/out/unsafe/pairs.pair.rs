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
    let mut source: CxxPair<Option<Box<i32>>, i32> = CxxPair {
        first: (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32)))),
        second: (2),
    };
    let _dtor_source = DestroyGuard::new(&raw mut source);
    object!(target, (CxxPair<Option<Box<i32>>, i32>), |target| {
        Constructor::construct((target), ((&mut source).bind_rvalue(),))
    });
    assert!(
        ((*(target.first)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (1))
    );
    assert!(((target.second) == (2)));
    assert!(((source.first).is_none()));
    assert!(((source.second) == (2)));
}
pub unsafe fn test_1() {
    let mut owner: Option<Box<i32>> = Some(Box::from_raw((Box::leak(Box::new(3)) as *mut i32)));
    let _dtor_owner = DestroyGuard::new(&raw mut owner);
    let mut moved: CxxPair<Option<Box<i32>>, i32> = CxxPair {
        first: ((owner).take()),
        second: (1),
    };
    let _dtor_moved = DestroyGuard::new(&raw mut moved);
    assert!(
        (((owner)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
    assert!(
        ((*(moved.first)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (3))
    );
    assert!(((moved.second) == (1)));
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut moved_text: CxxPair<Vec<libc::c_char>, i32> = CxxPair {
        first: (std::mem::replace((&mut text), vec![0])),
        second: (2),
    };
    let _dtor_moved_text = DestroyGuard::new(&raw mut moved_text);
    assert!(
        ((moved_text.first) == {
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
    let mut copied: CxxPair<CxxVector<i32>, i32> = CxxPair {
        first: ((values).clone()),
        second: (3),
    };
    let _dtor_copied = DestroyGuard::new(&raw mut copied);
    assert!((((values).size()) == (2_usize)));
    assert!(
        ((((copied.first).size()) == (2_usize)) && ((*(copied.first).element((1_usize))) == (7)))
    );
    let mut referent: i32 = 5;
    let mut bound: CxxPair<LvalueRef<Const<i32>>, libc::c_char> = CxxPair {
        first: (&mut referent).bind_lvalue_const(),
        second: ('c' as libc::c_char),
    };
    referent = 6;
    assert!(((*(bound.first.as_ptr() as *const i32)) == (6)));
    assert!(((bound.first.as_ptr() as *const i32) == ((&mut referent as *mut i32).cast_const())));
    assert!(((bound.second as i32) == (('c' as libc::c_char) as i32)));
}
pub unsafe fn test_2() {
    let mut source: CxxPair<i32, Option<Box<i32>>> = CxxPair {
        first: (0),
        second: (Some(Box::from_raw((Box::leak(Box::new(81)) as *mut i32)))),
    };
    let _dtor_source = DestroyGuard::new(&raw mut source);
    let mut original: *mut i32 = (source.second)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    object!(converted, (CxxPair<i64, Option<Box<i32>>>), |converted| {
        Constructor::construct((converted), ((&mut source).bind_rvalue(),))
    });
    assert!(((converted.first) == (0_i64)));
    assert!(
        (((converted.second)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*(converted.second)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (81))
    );
    assert!(
        (((source.second)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
}
pub unsafe fn test_3() {
    let mut source: CxxPair<i32, Option<Box<i32>>> = CxxPair {
        first: (4),
        second: (Some(Box::from_raw((Box::leak(Box::new(9)) as *mut i32)))),
    };
    let _dtor_source = DestroyGuard::new(&raw mut source);
    let mut original: *mut i32 = (source.second)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| v as *mut i32);
    let mut target: CxxPair<i64, Option<Box<i32>>> = CxxPair {
        first: 0_i64,
        second: None,
    };
    let _dtor_target = DestroyGuard::new(&raw mut target);
    AssignableFrom::assign_from((&mut target).bind_lvalue(), (&mut source).bind_rvalue()).as_ptr();
    assert!(((target.first) == (4_i64)));
    assert!(
        (((target.second)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            == (original))
    );
    assert!(
        ((*(target.second)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (9))
    );
    assert!(
        (((source.second)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null())
    );
}
pub unsafe fn test_4() {
    let mut a: CxxPair<i32, i32> = CxxPair {
        first: (1),
        second: (2),
    };
    let mut b: CxxPair<i32, i32> = CxxPair {
        first: (1),
        second: (3),
    };
    let mut c: CxxPair<i32, i32> = CxxPair {
        first: (2),
        second: (0),
    };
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
    let mut to_x: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut x).bind_lvalue(),
        second: (0),
    };
    let mut to_y: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut y).bind_lvalue(),
        second: (5),
    };
    CopyAssignable::copy_assign((&mut to_x).bind_lvalue(), (&mut to_y).bind_lvalue_const())
        .as_ptr();
    assert!(((x) == (2)));
    assert!(((to_x.first.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    assert!(((to_x.second) == (5)));
    y = 9;
    assert!(((*(to_x.first.as_ptr() as *mut i32)) == (2)));
    let mut u: i32 = 1;
    let mut v: i32 = 2;
    let mut at_u: CxxPair<*mut i32, i32> = CxxPair {
        first: (&mut u as *mut i32),
        second: (0),
    };
    let mut at_v: CxxPair<*mut i32, i32> = CxxPair {
        first: (&mut v as *mut i32),
        second: (5),
    };
    CopyAssignable::copy_assign((&mut at_u).bind_lvalue(), (&mut at_v).bind_lvalue_const())
        .as_ptr();
    assert!(((u) == (1)));
    assert!(((at_u.first) == (&mut v as *mut i32)));
}
pub unsafe fn test_6() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut to_x: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut x).bind_lvalue(),
        second: (0),
    };
    let mut to_y: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut y).bind_lvalue(),
        second: (5),
    };
    MoveAssignable::move_assign((&mut to_x).bind_lvalue(), (&mut to_y).bind_rvalue()).as_ptr();
    assert!(((x) == (2)));
    assert!(((y) == (2)));
    assert!(((to_x.first.as_ptr() as *mut i32) == (&mut x as *mut i32)));
}
pub unsafe fn test_7() {
    let mut x: i32 = 4;
    let mut y: i32 = 4;
    let mut to_x: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut x).bind_lvalue(),
        second: (0),
    };
    let mut to_y: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut y).bind_lvalue(),
        second: (0),
    };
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
    let mut to_x: CxxPair<LvalueRef<i32>, i32> = CxxPair {
        first: (&mut x).bind_lvalue(),
        second: (0),
    };
    (*((*(TupleElement::<0>::element((&mut to_x).bind_lvalue().as_ptr()))).as_ptr() as *mut i32)) =
        7;
    assert!(((x) == (7)));
    (*TupleElement::<1>::element((&mut to_x).bind_lvalue().as_ptr())) = 3;
    assert!(((to_x.second) == (3)));
}
pub unsafe fn test_9() {
    let mut x: i32 = 1;
    let mut read_only: CxxPair<LvalueRef<Const<i32>>, i32> = CxxPair {
        first: (&mut x).bind_lvalue_const(),
        second: (0),
    };
    x = 5;
    assert!(((*(read_only.first.as_ptr() as *const i32)) == (5)));
    assert!(((read_only.first.as_ptr() as *const i32) == ((&mut x as *mut i32).cast_const())));
}
pub unsafe fn test_10() {
    let mut x: i32 = 2;
    let mut owned: CxxPair<RvalueRef<i32>, i32> = CxxPair {
        first: (&mut x).bind_rvalue(),
        second: (0),
    };
    (*(owned.first.as_ptr() as *mut i32)) = 7;
    assert!(((x) == (7)));
    assert!(((owned.first.as_ptr() as *mut i32) == (&mut x as *mut i32)));
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut to_a: CxxPair<RvalueRef<i32>, i32> = CxxPair {
        first: (&mut a).bind_rvalue(),
        second: (0),
    };
    let mut to_b: CxxPair<RvalueRef<i32>, i32> = CxxPair {
        first: (&mut b).bind_rvalue(),
        second: (0),
    };
    MoveAssignable::move_assign((&mut to_a).bind_lvalue(), (&mut to_b).bind_rvalue()).as_ptr();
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
pub unsafe fn __cpp2rust_init_globals() {}

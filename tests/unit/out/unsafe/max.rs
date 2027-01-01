#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut xs_1: std::cell::LazyCell<[i32; 2]> = std::cell::LazyCell::new(|| unsafe { [1, 2] });
pub unsafe fn size_of_2(mut i: i32) -> usize {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return (((i) * (3)) as usize);
}
pub unsafe fn pick_3(mut i: i32) -> LvalueRef<i32> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return <LvalueRef<i32>>::bind(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut xs_1))[(i) as usize],
    );
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Bag {
    pub n: i32,
}
impl Bag {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Bag>>) {
        (&raw mut (*this).n).write((*o).n);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    }
}
pub unsafe fn operator_lt_4(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    return (((*a).n) < ((*b).n));
}
pub unsafe fn make_5(__return: *mut Bag, mut n: i32) {
    Bag::constructor_1(__return, n);
    return;
}
pub unsafe fn clamp_6(mut x: i32, mut lo: i32, mut hi: i32) -> i32 {
    return ({
        let __a = (({
            let __a = (&mut x).bind_lvalue_const().as_const_ptr();
            let __b = (&mut lo).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const i32)
            .bind_lvalue_const()
            .as_const_ptr();
        let __b = (&mut hi).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
}
pub unsafe fn larger_7(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    return ({
        let __a = (a.as_ptr() as *const i32)
            .bind_lvalue_const()
            .as_const_ptr();
        let __b = (b.as_ptr() as *const i32)
            .bind_lvalue_const()
            .as_const_ptr();
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .bind_lvalue_const();
}
pub unsafe fn max_references_8() {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let r: LvalueRef<Const<i32>> = ({
        let __a = (&mut a).bind_lvalue_const().as_const_ptr();
        let __b = (&mut b).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .bind_lvalue_const();
    b = 9;
    assert!(((*r) == (9)));
    let mut p: *const i32 = (({
        let __a = (&mut a).bind_lvalue_const().as_const_ptr();
        let __b = (&mut b).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .as_ptr() as *const i32);
    a = -4_i32;
    assert!(
        (((*p) == (-4_i32))
            && (((larger_7(
                <LvalueRef<Const<i32>>>::bind(&a),
                <LvalueRef<Const<i32>>>::bind(&b),
            ))
            .as_ptr() as *const i32)
                == ((&mut b as *mut i32).cast_const())))
    );
    let mut i: i32 = 0;
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            (((*{
                temporary!(__tmp_1 = 5);
                ((match (<LvalueRef<Const<i32>>>::bind(
                    (&mut (i.postfix_inc()) as *const i32),
                ),)
                {
                    (__tmp_0,) => {
                        let __a = (__tmp_0.as_ptr() as *const i32)
                            .bind_lvalue_const()
                            .as_const_ptr();
                        let __b = (&mut __tmp_1).bind_lvalue_const().as_const_ptr();
                        if LessThanComparable::is_less(
                            __a.bind_lvalue_const(),
                            __b.bind_lvalue_const(),
                        ) {
                            __b.bind_lvalue_const()
                        } else {
                            __a.bind_lvalue_const()
                        }
                    }
                })
                .as_ptr() as *const i32)
            }) == (5))
                && ((i) == (1)))
        )
    };
}
pub static mut less_calls_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Reversed {
    pub n: i32,
}
impl Reversed {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = (this.as_ptr() as *const Reversed);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_9)).prefix_inc();
        return (((*this).n) > ((*o).n));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = (this.as_ptr() as *const Reversed);
        return (((*this).n) == ((*o).n));
    }
}
pub type Level = i32;
pub const Level_kLow: Level = 0;
pub const Level_kHigh: Level = 1;
pub unsafe fn max_arrays_10() {
    let mut a: CxxArray<Reversed, 2> = {
        temporary!(__tmp_2: [ Reversed ; 2] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_2 = [Reversed { n: 1 }, Reversed { n: 2 },]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    let mut b: CxxArray<Reversed, 2> = {
        temporary!(__tmp_3: [ Reversed ; 2] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_3 = [Reversed { n: 1 }, Reversed { n: 3 },]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    object!(largest, (CxxArray<Reversed, 2>), |largest| {
        Constructor::construct(
            (largest),
            ((({
                let __a = (&mut a).bind_lvalue_const().as_const_ptr();
                let __b = (&mut b).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const CxxArray<Reversed, 2>)
                .bind_lvalue_const(),),
        )
    });
    assert!(
        ((((*(((&raw mut (*(&mut largest).bind_lvalue().as_ptr()).elems[(1_usize)]).bind_lvalue())
            .as_ptr() as *mut Reversed))
            .n) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_9)) == (4)))
    );
    assert!(
        (((*(((&raw const (*(({
            let __a = (&mut a).bind_lvalue_const().as_const_ptr();
            let __b = (&mut b).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const CxxArray<Reversed, 2>)
            .bind_lvalue_const()
            .as_const_ptr())
        .elems[(1_usize)])
            .bind_lvalue_const())
        .as_ptr() as *const Reversed))
            .n)
            == (3))
    );
    let mut c: CxxArray<i32, 2> = {
        temporary!(__tmp_4: [ i32 ; 2] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_4 = [1, 5,]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    let mut d: CxxArray<i32, 2> = {
        temporary!(__tmp_5: [ i32 ; 2] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_5 = [1, 7,]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    assert!(
        ((((&raw const (*(({
            let __a = (&mut c).bind_lvalue_const().as_const_ptr();
            let __b = (&mut d).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const CxxArray<i32, 2>)
            .bind_lvalue_const()
            .as_const_ptr())
        .elems[(1_usize)])
            .bind_lvalue_const()
            .read())
            == (7))
            && (((&raw const (*(({
                let __a = (&mut c).bind_lvalue_const().as_const_ptr();
                let __b = (&mut d).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const CxxArray<i32, 2>)
                .bind_lvalue_const()
                .as_const_ptr())
            .elems[(1_usize)])
                .bind_lvalue_const()
                .read())
                == (5)))
    );
    assert!(
        ((((((is_lt(array_three_way(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        ))) && (is_gt(array_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))) && (is_lteq(array_three_way(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))) && (is_gteq(array_three_way(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))) && (NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))) && (!(Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        ))))
    );
    object!(e, (CxxPair<Reversed, i32>), |e| {
        <Reversed as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(e)).first,
            Reversed { n: 1 },
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(e)).second, 1)
    });
    object!(f, (CxxPair<Reversed, i32>), |f| {
        <Reversed as ConstructibleFrom<_, _>>::construct_from(
            &raw mut (*(f)).first,
            Reversed { n: 2 },
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(f)).second, 0)
    });
    assert!(
        (((((*(({
            let __a = (&mut e).bind_lvalue_const().as_const_ptr();
            let __b = (&mut f).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const CxxPair<Reversed, i32>))
            .first
            .n)
            == (1))
            && (LessThanComparable::is_less(
                (&mut f).bind_lvalue_const(),
                (&mut e).bind_lvalue_const()
            )))
            && (NotEqualComparable::is_not_equal(
                (&mut e).bind_lvalue_const(),
                (&mut f).bind_lvalue_const()
            )))
    );
    let mut low: Level = Level_kLow;
    let mut high: Level = Level_kHigh;
    assert!(
        (({
            let __a = (&mut low).bind_lvalue_const().as_const_ptr();
            let __b = (&mut high).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        }
        .read())
            == (Level_kHigh))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x1: i32 = 1;
    let mut x2: i32 = 2;
    let mut x3: i32 = 10;
    let mut x4: i32 = 20;
    let mut p1: *mut i32 = (&mut x1 as *mut i32);
    let mut p2: *mut i32 = (&mut x2 as *mut i32);
    let mut r1: i32 = ({
        let __a = (&mut x1).bind_lvalue_const().as_const_ptr();
        let __b = (&mut x2).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r2: i32 = ({
        let __a = (&mut x3).bind_lvalue_const().as_const_ptr();
        let __b = (&mut x4).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r3: i32 = ({
        let __a = (p1).bind_lvalue_const().as_const_ptr();
        let __b = (&mut x2).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r4: i32 = ({
        let __a = (p2).bind_lvalue_const().as_const_ptr();
        let __b = (&mut x3).bind_lvalue_const().as_const_ptr();
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r5: i32 = {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        (*{
            temporary!(__tmp_6 = 30);
            temporary!(__tmp_7 = 40);
            (({
                let __a = (&mut __tmp_6).bind_lvalue_const().as_const_ptr();
                let __b = (&mut __tmp_7).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const i32)
        })
    };
    assert!(((((((r1) + (r2)) + (r3)) + (r4)) + (r5)) == (56)));
    let mut values: [i32; 4] = [1, 7, 7, 3];
    object!(max, (*mut i32), |max| {
        temporary!(__tmp_8: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut i32 = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_8 = values.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_9 = values.as_mut_ptr().offset((4) as isize)))
                .bind_parameter_object()
                .as_ptr();
            Constructor::construct((max), (__it.bind_lvalue_const(),));
            if NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    if LessThanComparable::is_less(
                        Indirection::indirection((max).bind_lvalue_const()),
                        Indirection::indirection(__it.bind_lvalue_const()),
                    ) {
                        CopyAssignable::copy_assign((max).bind_lvalue(), __it.bind_lvalue_const());
                    }
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
            }
        }
    });
    assert!(((max) == (values.as_mut_ptr().offset((1) as isize))));
    assert!(
        ((({
            let __a = ((pick_3(0)).as_ptr() as *mut i32)
                .bind_lvalue_const()
                .as_const_ptr();
            let __b = ((pick_3(1)).as_ptr() as *mut i32)
                .bind_lvalue_const()
                .as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        }
        .read())
            == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2)))
    );
    assert!(
        ((({
            let __a = ((pick_3(1)).as_ptr() as *mut i32)
                .bind_lvalue_const()
                .as_const_ptr();
            let __b = ((pick_3(0)).as_ptr() as *mut i32)
                .bind_lvalue_const()
                .as_const_ptr();
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        }
        .read())
            == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4)))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) = 0;
    {
        temporary!(__tmp_11: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_13: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_15: Bag = ZeroInitialization::zero_init());
        temporary!(__tmp_17: Bag = ZeroInitialization::zero_init());
        assert!(
            ((((*((match (
                <LvalueRef<Const<Bag>>>::bind(
                    (temporary!(__tmp_11, make_5(&raw mut __tmp_11, 1,)) as *const Bag)
                ),
                <LvalueRef<Const<Bag>>>::bind(
                    (temporary!(__tmp_13, make_5(&raw mut __tmp_13, 2,)) as *const Bag)
                ),
            ) {
                (__tmp_10, __tmp_12) => {
                    {
                        let __a = (__tmp_10.as_ptr() as *const Bag)
                            .bind_lvalue_const()
                            .as_const_ptr();
                        let __b = (__tmp_12.as_ptr() as *const Bag)
                            .bind_lvalue_const()
                            .as_const_ptr();
                        if LessThanComparable::is_less(
                            __a.bind_lvalue_const(),
                            __b.bind_lvalue_const(),
                        ) {
                            __b.bind_lvalue_const()
                        } else {
                            __a.bind_lvalue_const()
                        }
                    }
                }
            })
            .as_ptr() as *const Bag))
                .n)
                == (2))
                && (((*((match (
                    <LvalueRef<Const<Bag>>>::bind(
                        (temporary!(__tmp_15, make_5(&raw mut __tmp_15, 1,)) as *const Bag)
                    ),
                    <LvalueRef<Const<Bag>>>::bind(
                        (temporary!(__tmp_17, make_5(&raw mut __tmp_17, 2,)) as *const Bag)
                    ),
                ) {
                    (__tmp_14, __tmp_16) => {
                        {
                            let __a = (__tmp_14.as_ptr() as *const Bag)
                                .bind_lvalue_const()
                                .as_const_ptr();
                            let __b = (__tmp_16.as_ptr() as *const Bag)
                                .bind_lvalue_const()
                                .as_const_ptr();
                            if LessThanComparable::is_less(
                                __b.bind_lvalue_const(),
                                __a.bind_lvalue_const(),
                            ) {
                                __b.bind_lvalue_const()
                            } else {
                                __a.bind_lvalue_const()
                            }
                        }
                    }
                })
                .as_ptr() as *const Bag))
                    .n)
                    == (1)))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (0)));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                {
                    temporary!(__tmp_19: u64 = ZeroInitialization::zero_init());
                    temporary!(__tmp_20: u64 = ZeroInitialization::zero_init());
                    largest = ((*{
                        temporary!(__tmp_20 = (largest as u64));
                        ((match (<LvalueRef<Const<u64>>>::bind(
                            (temporary!(__tmp_19 = (size_of_2(i,) as u64)) as *const u64),
                        ),)
                        {
                            (__tmp_18,) => {
                                let __a = (&mut __tmp_20).bind_lvalue_const().as_const_ptr();
                                let __b = (__tmp_18.as_ptr() as *const u64)
                                    .bind_lvalue_const()
                                    .as_const_ptr();
                                if LessThanComparable::is_less(
                                    __a.bind_lvalue_const(),
                                    __b.bind_lvalue_const(),
                                ) {
                                    __b.bind_lvalue_const()
                                } else {
                                    __a.bind_lvalue_const()
                                }
                            }
                        })
                        .as_ptr() as *const u64)
                    }) as usize)
                };
            }
            i.prefix_inc();
        }
    }
    assert!(
        (((largest) == (6_usize))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (3)))
    );
    assert!((((clamp_6(7, 0, 5,)) == (5)) && ((clamp_6(-3_i32, 0, 5,)) == (0))));
    max_references_8();
    max_arrays_10();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
impl IsThreeWayComparable for Reversed {
    type Type = FalseType;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(
            ({
                let _a: LvalueRef<Const<Self>> = (a).bind_lvalue_const();
                operator_lt_4(_a, (b).bind_lvalue_const())
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Reversed {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Reversed {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
    std::cell::LazyCell::force(&*&raw const xs_1);
    std::cell::LazyCell::force(&*&raw const less_calls_9);
}

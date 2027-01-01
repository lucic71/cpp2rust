#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        return (((*this).x) == ((*o).x));
    }
}
pub unsafe fn find_and_fill_scalars_0() {
    let mut x: i32 = 6;
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&mut x).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        }
    };
    (*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr() as *mut i32)) = 1;
    x = 1;
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_2, {
                    let __it = (temporary!(
                        __tmp_3,
                        (&raw mut __tmp_3).write(CxxVector::begin((&mut v).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_4,
                        (&raw mut __tmp_4).write(CxxVector::end((&mut v).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&mut x).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_2), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_5,
                    Addition::addition(
                        (&raw mut __tmp_5),
                        (temporary!(
                            __tmp_6,
                            (&raw mut __tmp_6).write(CxxVector::begin((&mut v).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        (&mut (2_isize))
                            .bind_parameter_object()
                            .as_ptr()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_7,
                    match (
                        <LvalueRef<RandomAccessIterator<i32>>>::bind(
                            (temporary!(
                                __tmp_9,
                                (&raw mut __tmp_9).write(CxxVector::begin((&mut v).bind_lvalue()))
                            ) as *mut RandomAccessIterator<i32>)
                        ),
                        <LvalueRef<RandomAccessIterator<i32>>>::bind(
                            (temporary!(
                                __tmp_11,
                                (&raw mut __tmp_11).write(CxxVector::end((&mut v).bind_lvalue()))
                            ) as *mut RandomAccessIterator<i32>)
                        ),
                        <LvalueRef<Const<i32>>>::bind(
                            (((CxxVector::element((&mut v).bind_lvalue(), (3_usize))).as_ptr()
                                as *mut i32) as *const i32)
                        ),
                    ) {
                        (__tmp_8, __tmp_10, __tmp_12) => {
                            {
                                let __it = (__tmp_8.as_ptr() as *mut RandomAccessIterator<i32>)
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (__tmp_10.as_ptr() as *mut RandomAccessIterator<i32>)
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (__tmp_12.as_ptr() as *const i32).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_7), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_13,
                    (&raw mut __tmp_13).write(CxxVector::begin((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
    object!(v_begin, (RandomAccessIterator<i32>), |v_begin| (v_begin)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    object!(v_end, (RandomAccessIterator<i32>), |v_end| (v_end)
        .write(CxxVector::end((&mut v).bind_lvalue())));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match (<LvalueRef<Const<i32>>>::bind(
            (temporary!(__tmp_15 = 2) as *const i32),
        ),)
        {
            (__tmp_14,) => {
                let __it = (temporary!(
                    __tmp_16,
                    Constructor::construct(
                        (&raw mut __tmp_16),
                        ((&mut v_begin).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_17,
                    Constructor::construct(
                        (&raw mut __tmp_17),
                        ((&mut v_end).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (__tmp_14.as_ptr() as *const i32).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct((it), (__it.bind_rvalue(),));
            }
        }
    });
    let mut v_result_true: bool = {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (temporary!(
                __tmp_18,
                (&raw mut __tmp_18).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_lvalue_const(),
        )
    };
    object!(m, (Map<i32, CxxPair<i32, f64>>), |m| (m).write(Map::new()));
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || 0_f64))
    .as_ptr() as *mut f64)) = 1_f64;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (2)).bind_rvalue().as_ptr(), || 0_f64))
    .as_ptr() as *mut f64)) = 2_f64;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (3)).bind_rvalue().as_ptr(), || 0_f64))
    .as_ptr() as *mut f64)) = 3_f64;
    object!(
        m_begin,
        (BidirectionalIterator<CxxPair<i32, f64>>),
        |m_begin| (m_begin).write((*(&mut m).bind_lvalue().as_ptr()).begin())
    );
    object!(m_end, (BidirectionalIterator<CxxPair<i32, f64>>), |m_end| {
        (m_end).write((*(&mut m).bind_lvalue().as_ptr()).end())
    });
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_19,
                        match (<LvalueRef<Const<i32>>>::bind((&mut (2) as *const i32)),) {
                            (__tmp_20,) => {
                                {
                                    let __it = (temporary!(
                                        __tmp_21,
                                        (&raw mut __tmp_21)
                                            .write(CxxVector::begin((&mut v).bind_lvalue()))
                                    ))
                                    .bind_parameter_object()
                                    .as_ptr();
                                    let __last = (temporary!(
                                        __tmp_22,
                                        (&raw mut __tmp_22)
                                            .write(CxxVector::begin((&mut v).bind_lvalue()))
                                    ))
                                    .bind_parameter_object()
                                    .as_ptr();
                                    while NotEqualComparable::is_not_equal(
                                        __it.bind_lvalue_const(),
                                        __last.bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                        (__tmp_20.as_ptr() as *const i32).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                    }
                                    Constructor::construct(
                                        (&raw mut __tmp_19),
                                        (__it.bind_rvalue(),),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_23,
                        (&raw mut __tmp_23).write(CxxVector::begin((&mut v).bind_lvalue()))
                    ))
                    .bind_lvalue_const()
                )))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3, 4, 5,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            5
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_24,
                    match (<LvalueRef<Const<i32>>>::bind((&mut (4) as *const i32)),) {
                        (__tmp_25,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_26,
                                    Addition::addition(
                                        (&raw mut __tmp_26),
                                        (temporary!(
                                            __tmp_27,
                                            (&raw mut __tmp_27)
                                                .write(CxxVector::begin((&mut w).bind_lvalue()))
                                        ))
                                        .bind_lvalue_const(),
                                        (&mut (2_isize))
                                            .bind_parameter_object()
                                            .as_ptr()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_28,
                                    (&raw mut __tmp_28)
                                        .write(CxxVector::end((&mut w).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (__tmp_25.as_ptr() as *const i32).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_24), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_29,
                    Addition::addition(
                        (&raw mut __tmp_29),
                        (temporary!(
                            __tmp_30,
                            (&raw mut __tmp_30).write(CxxVector::begin((&mut w).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        (&mut (3_isize))
                            .bind_parameter_object()
                            .as_ptr()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_31,
                    match (<LvalueRef<Const<i32>>>::bind((&mut (1) as *const i32)),) {
                        (__tmp_32,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_33,
                                    Addition::addition(
                                        (&raw mut __tmp_33),
                                        (temporary!(
                                            __tmp_34,
                                            (&raw mut __tmp_34)
                                                .write(CxxVector::begin((&mut w).bind_lvalue()))
                                        ))
                                        .bind_lvalue_const(),
                                        (&mut (2_isize))
                                            .bind_parameter_object()
                                            .as_ptr()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_35,
                                    (&raw mut __tmp_35)
                                        .write(CxxVector::end((&mut w).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (__tmp_32.as_ptr() as *const i32).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_31), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_36,
                    (&raw mut __tmp_36).write(CxxVector::end((&mut w).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_37,
                    match (<LvalueRef<Const<i32>>>::bind((&mut (5) as *const i32)),) {
                        (__tmp_38,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_39,
                                    Addition::addition(
                                        (&raw mut __tmp_39),
                                        (temporary!(
                                            __tmp_40,
                                            (&raw mut __tmp_40)
                                                .write(CxxVector::begin((&mut w).bind_lvalue()))
                                        ))
                                        .bind_lvalue_const(),
                                        (&mut (2_isize))
                                            .bind_parameter_object()
                                            .as_ptr()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_41,
                                    Addition::addition(
                                        (&raw mut __tmp_41),
                                        (temporary!(
                                            __tmp_42,
                                            (&raw mut __tmp_42)
                                                .write(CxxVector::begin((&mut w).bind_lvalue()))
                                        ))
                                        .bind_lvalue_const(),
                                        (&mut (4_isize))
                                            .bind_parameter_object()
                                            .as_ptr()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (__tmp_38.as_ptr() as *const i32).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_37), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_43,
                    Addition::addition(
                        (&raw mut __tmp_43),
                        (temporary!(
                            __tmp_44,
                            (&raw mut __tmp_44).write(CxxVector::begin((&mut w).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        (&mut (4_isize))
                            .bind_parameter_object()
                            .as_ptr()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(p, (CxxVector<P>), |p| Constructor::construct(
        (p),
        ((&mut (CxxInitializerList::new(
            (&mut ([P { x: 0 }, P { x: 1 }, P { x: 2 },]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<P>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_47: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_45,
                    match (<LvalueRef<Const<P>>>::bind((&mut (P { x: 1 }) as *const P)),) {
                        (__tmp_46,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_47,
                                    (&raw mut __tmp_47)
                                        .write(CxxVector::begin((&mut p).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_48,
                                    (&raw mut __tmp_48)
                                        .write(CxxVector::end((&mut p).bind_lvalue()))
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (__tmp_46.as_ptr() as *const P).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_45), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_49,
                    Addition::addition(
                        (&raw mut __tmp_49),
                        (temporary!(
                            __tmp_50,
                            (&raw mut __tmp_50).write(CxxVector::begin((&mut p).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        (&mut (1_isize))
                            .bind_parameter_object()
                            .as_ptr()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    find_and_fill_scalars_0();
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, mut a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
impl IsNothrowMoveConstructible for P {
    type Type = TrueType;
}
impl IsCopyConstructible for P {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

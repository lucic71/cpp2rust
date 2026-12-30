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
pub struct p38_insert_range_by_conversion_function_Ratio {
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return (*this).num;
    }
}
pub unsafe fn test_0() {
    let mut ratios: [p38_insert_range_by_conversion_function_Ratio; 2] = [
        p38_insert_range_by_conversion_function_Ratio { num: 1 },
        p38_insert_range_by_conversion_function_Ratio { num: 2 },
    ];
    object!(longs, (CxxVector<i64>), |longs| Constructor::construct(
        (longs),
        ()
    ));
    {
        temporary!(__tmp_1: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::construct(
                        (&raw mut __tmp_0),
                        ((temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::end((&mut longs).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ratios.as_mut_ptr())).bind_parameter_object(),
                (&mut (ratios.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((CxxVector::element((&mut longs).bind_lvalue(), (0_usize)).read()) == (1_i64))
            && ((CxxVector::element((&mut longs).bind_lvalue(), (1_usize)).read()) == (2_i64)))
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_best_conversion_function_Level {
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub unsafe fn to_i16(this: LvalueRef<Const<Self>>) -> i16 {
        let this = (this.as_ptr() as *const p38_insert_range_best_conversion_function_Level);
        return ((*this).raw_ as i16);
    }
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const p38_insert_range_best_conversion_function_Level);
        return (((*this).raw_ as i64) * (100_i64));
    }
}
pub unsafe fn test_1() {
    let mut levels: [p38_insert_range_best_conversion_function_Level; 2] = [
        p38_insert_range_best_conversion_function_Level { raw_: 3 },
        p38_insert_range_best_conversion_function_Level { raw_: 4 },
    ];
    object!(ints, (CxxVector<i32>), |ints| Constructor::construct(
        (ints),
        ()
    ));
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut ints).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (&raw mut __tmp_2),
                        ((temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::end((&mut ints).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (levels.as_mut_ptr())).bind_parameter_object(),
                (&mut (levels.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((CxxVector::element((&mut ints).bind_lvalue(), (0_usize)).read()) == (3))
            && ((CxxVector::element((&mut ints).bind_lvalue(), (1_usize)).read()) == (4)))
    );
}
pub unsafe fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_5: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_4: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        assert!(
            ((CxxVector::size(
                (({
                    let __this = (&mut v).bind_lvalue().as_ptr();
                    CxxVector::assign_list(
                        LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                        (temporary!(
                            __tmp_4 = CxxInitializerList::new(
                                (temporary!(__tmp_5 = [4, 5,]))
                                    .bind_lvalue_const()
                                    .as_const_ptr()
                                    .cast::<i32>(),
                                2
                            )
                        ))
                        .bind_parameter_object(),
                    );
                    __this.bind_lvalue()
                })
                .as_ptr() as *mut CxxVector<i32>)
                    .bind_lvalue_const()
            )) == (2_usize))
        )
    };
    assert!(
        (((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (4))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (5)))
    );
    {
        temporary!(__tmp_7: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            let __this = (&mut v).bind_lvalue().as_ptr();
            CxxVector::assign_list(
                LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                (temporary!(
                    __tmp_6 = CxxInitializerList::new(
                        (temporary!(__tmp_7 = [6, 7, 8, 9,]))
                            .bind_lvalue_const()
                            .as_const_ptr()
                            .cast::<i32>(),
                        4
                    )
                ))
                .bind_parameter_object(),
            );
            __this.bind_lvalue()
        }
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (6)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (9)))
    );
}
pub unsafe fn test_3() {
    object!(source, (CxxPair<Option<Box<i32>>, i32>), |source| {
        temporary!(__tmp_8: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            <Option<Box<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).first,
                (<RvalueRef<Option<Box<i32>>>>::bind(temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8)
                        .write(Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))))
                )),),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(source)).second, 2)
        }
    });
    object!(
        pairs,
        (CxxVector<CxxPair<Option<Box<i32>>, i32>>),
        |pairs| Constructor::construct((pairs), ())
    );
    {
        temporary!(__tmp_10: RandomAccessIterator<CxxPair<Option<Box<i32>>, i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<CxxPair<Option<Box<i32>>, i32>> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<CxxPair<Option<Box<i32>>, i32>> =
                ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut pairs).bind_lvalue(),
                (temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (&raw mut __tmp_9),
                        ((temporary!(
                            __tmp_10,
                            (&raw mut __tmp_10).write(CxxVector::end((&mut pairs).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (((&mut source).bind_lvalue()).as_ptr() as *mut CxxPair<Option<Box<i32>>, i32>)
                    .bind_rvalue(),
            ));
        }
    };
    assert!(
        (((*(&mut (*((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut CxxPair<Option<Box<i32>>, i32>))
            .first)
            .bind_lvalue_const()
            .as_const_ptr())
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
        .bind_lvalue()
        .read())
            == (1))
    );
    assert!(((*(&mut source.first).bind_lvalue_const().as_const_ptr()).is_none()));
    assert!(((source.second) == (2)));
}
pub unsafe fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3, 4, 5,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            5
        )))
            .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (it).write(CxxVector::erase_range(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_11,
                Constructor::construct(
                    (&raw mut __tmp_11),
                    ((temporary!(
                        __tmp_12,
                        Addition::addition(
                            (&raw mut __tmp_12),
                            (temporary!(
                                __tmp_13,
                                (&raw mut __tmp_13).write(CxxVector::begin((&mut v).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            (&mut (1_isize))
                                .bind_parameter_object()
                                .as_ptr()
                                .bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_14,
                Constructor::construct(
                    (&raw mut __tmp_14),
                    ((temporary!(
                        __tmp_15,
                        Addition::addition(
                            (&raw mut __tmp_15),
                            (temporary!(
                                __tmp_16,
                                (&raw mut __tmp_16).write(CxxVector::begin((&mut v).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            (&mut (3_isize))
                                .bind_parameter_object()
                                .as_ptr()
                                .bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        ))
    });
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_17,
                    Addition::addition(
                        (&raw mut __tmp_17),
                        (temporary!(
                            __tmp_18,
                            (&raw mut __tmp_18).write(CxxVector::begin((&mut v).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        (&mut (1_isize))
                            .bind_parameter_object()
                            .as_ptr()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            )) && ((Indirection::indirection((&mut it).bind_lvalue_const()).read()) == (4)))
        )
    };
    assert!(
        (((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (4)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (5)))
    );
    {
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_19,
                    (&raw mut __tmp_19).write(CxxVector::erase_range(
                        (&mut v).bind_lvalue(),
                        (temporary!(
                            __tmp_20,
                            Constructor::construct(
                                (&raw mut __tmp_20),
                                ((temporary!(
                                    __tmp_21,
                                    (&raw mut __tmp_21)
                                        .write(CxxVector::begin((&mut v).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_22,
                            Constructor::construct(
                                (&raw mut __tmp_22),
                                ((temporary!(
                                    __tmp_23,
                                    (&raw mut __tmp_23)
                                        .write(CxxVector::begin((&mut v).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_24,
                    (&raw mut __tmp_24).write(CxxVector::begin((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && ((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)))
        )
    };
    {
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut it).bind_lvalue(),
            (temporary!(
                __tmp_25,
                (&raw mut __tmp_25).write(CxxVector::erase_range(
                    (&mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_26,
                        Constructor::construct(
                            (&raw mut __tmp_26),
                            ((temporary!(
                                __tmp_27,
                                Addition::addition(
                                    (&raw mut __tmp_27),
                                    (temporary!(
                                        __tmp_28,
                                        (&raw mut __tmp_28)
                                            .write(CxxVector::begin((&mut v).bind_lvalue()))
                                    ))
                                    .bind_lvalue_const(),
                                    (&mut (1_isize))
                                        .bind_parameter_object()
                                        .as_ptr()
                                        .bind_lvalue_const()
                                )
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_29,
                        Constructor::construct(
                            (&raw mut __tmp_29),
                            ((temporary!(
                                __tmp_30,
                                (&raw mut __tmp_30).write(CxxVector::end((&mut v).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                ))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_31,
                    (&raw mut __tmp_31).write(CxxVector::end((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && ((CxxVector::size((&mut v).bind_lvalue_const())) == (1_usize)))
        )
    };
}
pub unsafe fn test_5() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([7, 8,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2
        )))
            .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
        (&mut (src.as_mut_ptr().offset((5) as isize))).bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (4_usize)).read()) == (5)))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr().offset((1) as isize))).bind_parameter_object(),
        (&mut (src.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (3)))
    );
    assert!(((CxxVector::capacity((&mut v).bind_lvalue_const())) >= (5_usize)));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
        (&mut (src.as_mut_ptr().offset((4) as isize))).bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (4)))
    );
    object!(other, (CxxVector<i32>), |other| Constructor::construct(
        (other),
        ((&mut (CxxInitializerList::new(
            (&mut ([9, 10, 11,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::assign_iterators(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_32,
                (&raw mut __tmp_32).write(CxxVector::begin((&mut other).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_33,
                (&raw mut __tmp_33).write(CxxVector::end((&mut other).bind_lvalue()))
            ))
            .bind_parameter_object(),
        )
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (9)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (11)))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
        (&mut (src.as_mut_ptr())).bind_parameter_object(),
    );
    assert!((CxxVector::empty((&mut v).bind_lvalue_const())));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p63_assign_input_iterators_Input {
    pub p: *mut i32,
}
impl p63_assign_input_iterators_Input {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const p63_assign_input_iterators_Input);
        return <LvalueRef<i32>>::bind(&mut (*(*this).p));
    }
    pub unsafe fn operator_inc_2(
        this: LvalueRef<Self>,
    ) -> LvalueRef<p63_assign_input_iterators_Input> {
        let this = (this.as_ptr() as *mut p63_assign_input_iterators_Input);
        (*this).p.prefix_inc();
        return <LvalueRef<p63_assign_input_iterators_Input>>::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> p63_assign_input_iterators_Input {
        let this = (this.as_ptr() as *mut p63_assign_input_iterators_Input);
        let mut old: p63_assign_input_iterators_Input = (*this);
        (*this).p.prefix_inc();
        return old;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p63_assign_input_iterators_Input);
        return (((*this).p) == ((*other).p));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p63_assign_input_iterators_Input);
        return (((*this).p) != ((*other).p));
    }
}
pub unsafe fn test_6() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([7, 8,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2
        )))
            .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr(),
        }))
            .bind_parameter_object(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr().offset((5) as isize),
        }))
            .bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (4_usize)).read()) == (5)))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr().offset((1) as isize),
        }))
            .bind_parameter_object(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr().offset((3) as isize),
        }))
            .bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (3)))
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr(),
        }))
            .bind_parameter_object(),
        (&mut (p63_assign_input_iterators_Input {
            p: src.as_mut_ptr(),
        }))
            .bind_parameter_object(),
    );
    assert!((CxxVector::empty((&mut v).bind_lvalue_const())));
}
pub unsafe fn test_7() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new(
            (&mut ([4, 5]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2,
        )))
            .bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (4)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (5)))
    );
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new(
            (&mut ([6, 7, 8, 9]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            4,
        )))
            .bind_parameter_object(),
    );
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (6)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (9)))
    );
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct p67_assign_fill_Element {
    pub value: i32,
}
impl p67_assign_fill_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<p67_assign_fill_Element>>) {
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyAssignable for p67_assign_fill_Element {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> LvalueRef<p67_assign_fill_Element> {
        let this = (this.as_ptr() as *mut p67_assign_fill_Element);
        (*this).value = (*other).value;
        return <LvalueRef<p67_assign_fill_Element>>::bind(&mut (*this));
    }
}
pub unsafe fn test_8() {
    object!(v, (CxxVector<p67_assign_fill_Element>), |v| {
        Constructor::construct((v), ())
    });
    {
        temporary!(__tmp_34: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_34,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_34, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_35: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_35,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_35, 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_36: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            (3_usize),
            (temporary!(
                __tmp_36,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_36, 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (7)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (7)))
    );
    {
        temporary!(__tmp_37: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            (1_usize),
            (temporary!(
                __tmp_37,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_37, 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (1_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (8)))
    );
    {
        temporary!(__tmp_38: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            (5_usize),
            (temporary!(
                __tmp_38,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_38, 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (9)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize))).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (9)))
    );
}
pub unsafe fn test_9() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([4, 5,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2
        )))
            .bind_parameter_object(),)
    ));
    let first: LvalueRef<Const<i32>> =
        (CxxVector::front_const((&v).bind_lvalue_const())).bind_lvalue_const();
    assert!(
        (((*first) == (4))
            && ((CxxVector::front_const((&v).bind_lvalue_const()).read())
                == (CxxVector::element_const((&v).bind_lvalue_const(), (0_usize)).read())))
    );
}
pub unsafe fn test_10() {
    object!(source, (CxxPair<Option<Box<i32>>, i32>), |source| {
        temporary!(__tmp_39: Option<Box<i32>> = ZeroInitialization::zero_init());
        {
            <Option<Box<i32>> as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).first,
                (<RvalueRef<Option<Box<i32>>>>::bind(temporary!(
                    __tmp_39,
                    (&raw mut __tmp_39)
                        .write(Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))))
                )),),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(source)).second, 2)
        }
    });
    object!(
        pairs,
        (CxxVector<CxxPair<Option<Box<i32>>, i32>>),
        |pairs| Constructor::construct((pairs), ())
    );
    CxxVector::push_back_rvalue(
        (&mut pairs).bind_lvalue(),
        (((&mut source).bind_lvalue()).as_ptr() as *mut CxxPair<Option<Box<i32>>, i32>)
            .bind_rvalue(),
    );
    assert!(
        (((*(&mut (*((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut CxxPair<Option<Box<i32>>, i32>))
            .first)
            .bind_lvalue_const()
            .as_const_ptr())
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
        .bind_lvalue()
        .read())
            == (1))
    );
    assert!(((*(&mut source.first).bind_lvalue_const().as_const_ptr()).is_none()));
    assert!(((source.second) == (2)));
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
impl IteratorTraits for p63_assign_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = InputIteratorTag;
}
impl IsNothrowMoveConstructible for p67_assign_fill_Element {
    type Type = FalseType;
}
impl IsCopyConstructible for p67_assign_fill_Element {
    type Type = TrueType;
}
impl ConversionFunction<i64> for p38_insert_range_by_conversion_function_Ratio {
    unsafe fn convert(__return: *mut i64, mut from: RvalueRef<Self>) {
        __return.write((Self::to_i32(LvalueRef::bind(&(*from))) as i64));
    }
}
impl ConversionFunction<i32> for p38_insert_range_best_conversion_function_Level {
    unsafe fn convert(__return: *mut i32, mut from: RvalueRef<Self>) {
        __return.write((Self::to_i16(LvalueRef::bind(&(*from))) as i32));
    }
}
impl Swappable for p63_assign_input_iterators_Input {
    unsafe fn swap(mut t: LvalueRef<Self>, mut u: LvalueRef<Self>) {
        swap(
            (t.as_ptr() as *mut Self).bind_lvalue(),
            (u.as_ptr() as *mut Self).bind_lvalue(),
        );
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p63_assign_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        <LvalueRef<i32>>::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(mut a: LvalueRef<Self>) -> LvalueRef<Self> {
        <LvalueRef<Self>>::bind(
            &mut (*((Self::operator_inc_2(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, mut a: LvalueRef<Self>) {
        __return.write(Self::operator_post_inc_3(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p67_assign_fill_Element {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        p67_assign_fill_Element::constructor_2(
            __return,
            (args.as_ptr() as *mut Self).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p67_assign_fill_Element {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        p67_assign_fill_Element::constructor_2(
            __return,
            (args.as_ptr() as *const Self).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p63_assign_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p63_assign_input_iterators_Input {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub x: i32,
}
impl P {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.as_pointer();
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
    }
}
pub fn find_and_fill_scalars_0() {
    let x: Value<i32> = Rc::new(RefCell::new(6));
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_0,
                (__tmp_0.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object();
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    (x.as_pointer())
                        .bind_lvalue_const()
                        .as_pointer()
                        .bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        }
    };
    (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
        .as_pointer()
        .write(1);
    (*x.borrow_mut()) = 1;
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_2, {
                    let __it = (temporary!(
                        __tmp_3,
                        (__tmp_3.as_pointer())
                            .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_4,
                        (__tmp_4.as_pointer())
                            .write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                    ))
                    .bind_parameter_object();
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        (x.as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_2.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_5,
                    Addition::addition(
                        (__tmp_5.as_pointer()),
                        (temporary!(
                            __tmp_6,
                            (__tmp_6.as_pointer())
                                .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        ((Rc::new(RefCell::new(2_isize))).as_pointer())
                            .bind_parameter_object()
                            .as_pointer()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_7,
                    match (
                        <LvalueRef<RandomAccessIterator<i32>>>::bind(temporary!(
                            __tmp_9,
                            (__tmp_9.as_pointer())
                                .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                        )),
                        <LvalueRef<RandomAccessIterator<i32>>>::bind(temporary!(
                            __tmp_11,
                            (__tmp_11.as_pointer())
                                .write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                        )),
                        <LvalueRef<Const<i32>>>::bind(
                            (CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)))
                                .as_pointer()
                        ),
                    ) {
                        (__tmp_8, __tmp_10, __tmp_12) => {
                            {
                                let __it = ((__tmp_8.as_pointer()).clone()).bind_parameter_object();
                                let __last =
                                    ((__tmp_10.as_pointer()).clone()).bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_12.as_pointer()).clone())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_7.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_13,
                    (__tmp_13.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    object!(v_begin, (RandomAccessIterator<i32>), |v_begin| (v_begin
        .clone())
    .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    object!(v_end, (RandomAccessIterator<i32>), |v_end| (v_end.clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (<LvalueRef<Const<i32>>>::bind(temporary!(
            __tmp_15 = Rc::new(RefCell::new(2))
        )),)
        {
            (__tmp_14,) => {
                let __it = (temporary!(
                    __tmp_16,
                    Constructor::construct(
                        (__tmp_16.as_pointer()),
                        ((v_begin.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_17,
                    Constructor::construct(
                        (__tmp_17.as_pointer()),
                        ((v_end.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    ((__tmp_14.as_pointer()).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                Constructor::construct((it.clone()), (__it.as_pointer().bind_rvalue(),));
            }
        }
    });
    let mut v_result_true: bool = {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_18,
                (__tmp_18.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_lvalue_const(),
        )
    };
    object!(m, (Map<i32, CxxPair<i32, f64>>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_19 = Rc::new(RefCell::new(1)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_19.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_f64))
            })
            .as_pointer()
        }
        .write(1_f64)
    };
    {
        temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_20 = Rc::new(RefCell::new(2)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_20.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_f64))
            })
            .as_pointer()
        }
        .write(2_f64)
    };
    {
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_21 = Rc::new(RefCell::new(3)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_21.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_f64))
            })
            .as_pointer()
        }
        .write(3_f64)
    };
    object!(
        m_begin,
        (BidirectionalIterator<CxxPair<i32, f64>>),
        |m_begin| (m_begin.clone()).write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
    );
    object!(m_end, (BidirectionalIterator<CxxPair<i32, f64>>), |m_end| {
        (m_end.clone()).write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
    });
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer()).bind_lvalue_const(),
        (m_end.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_22,
                        match (<LvalueRef<Const<i32>>>::bind(
                            (Rc::new(RefCell::new(2))).as_pointer()
                        ),)
                        {
                            (__tmp_23,) => {
                                {
                                    let __it = (temporary!(
                                        __tmp_24,
                                        (__tmp_24.as_pointer()).write(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        ))
                                    ))
                                    .bind_parameter_object();
                                    let __last = (temporary!(
                                        __tmp_25,
                                        (__tmp_25.as_pointer()).write(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        ))
                                    ))
                                    .bind_parameter_object();
                                    while NotEqualComparable::is_not_equal(
                                        __it.as_pointer().bind_lvalue_const(),
                                        __last.as_pointer().bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                        ((__tmp_23.as_pointer()).clone())
                                            .bind_lvalue_const()
                                            .as_pointer()
                                            .bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            __it.as_pointer().bind_lvalue(),
                                        );
                                    }
                                    Constructor::construct(
                                        (__tmp_22.as_pointer()),
                                        (__it.as_pointer().bind_rvalue(),),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_26,
                        (__tmp_26.as_pointer())
                            .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                    ))
                    .bind_lvalue_const()
                )))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_27,
                    match (<LvalueRef<Const<i32>>>::bind(
                        (Rc::new(RefCell::new(4))).as_pointer()
                    ),)
                    {
                        (__tmp_28,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_29,
                                    Addition::addition(
                                        (__tmp_29.as_pointer()),
                                        (temporary!(
                                            __tmp_30,
                                            (__tmp_30.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        ((Rc::new(RefCell::new(2_isize))).as_pointer())
                                            .bind_parameter_object()
                                            .as_pointer()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_31,
                                    (__tmp_31.as_pointer())
                                        .write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_28.as_pointer()).clone())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_27.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_32,
                    Addition::addition(
                        (__tmp_32.as_pointer()),
                        (temporary!(
                            __tmp_33,
                            (__tmp_33.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        ((Rc::new(RefCell::new(3_isize))).as_pointer())
                            .bind_parameter_object()
                            .as_pointer()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_34,
                    match (<LvalueRef<Const<i32>>>::bind(
                        (Rc::new(RefCell::new(1))).as_pointer()
                    ),)
                    {
                        (__tmp_35,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_36,
                                    Addition::addition(
                                        (__tmp_36.as_pointer()),
                                        (temporary!(
                                            __tmp_37,
                                            (__tmp_37.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        ((Rc::new(RefCell::new(2_isize))).as_pointer())
                                            .bind_parameter_object()
                                            .as_pointer()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_38,
                                    (__tmp_38.as_pointer())
                                        .write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_35.as_pointer()).clone())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_34.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_39,
                    (__tmp_39.as_pointer()).write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_40,
                    match (<LvalueRef<Const<i32>>>::bind(
                        (Rc::new(RefCell::new(5))).as_pointer()
                    ),)
                    {
                        (__tmp_41,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_42,
                                    Addition::addition(
                                        (__tmp_42.as_pointer()),
                                        (temporary!(
                                            __tmp_43,
                                            (__tmp_43.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        ((Rc::new(RefCell::new(2_isize))).as_pointer())
                                            .bind_parameter_object()
                                            .as_pointer()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_44,
                                    Addition::addition(
                                        (__tmp_44.as_pointer()),
                                        (temporary!(
                                            __tmp_45,
                                            (__tmp_45.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        ((Rc::new(RefCell::new(4_isize))).as_pointer())
                                            .bind_parameter_object()
                                            .as_pointer()
                                            .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_41.as_pointer()).clone())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_40.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_46,
                    Addition::addition(
                        (__tmp_46.as_pointer()),
                        (temporary!(
                            __tmp_47,
                            (__tmp_47.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        ((Rc::new(RefCell::new(4_isize))).as_pointer())
                            .bind_parameter_object()
                            .as_pointer()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(p, (CxxVector<P>), |p| Constructor::construct(
        (p.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    P { x: 0 },
                    P { x: 1 },
                    P { x: 2 },
                ]))))
                .as_pointer())
                .bind_lvalue_const()
            ),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_50: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_48,
                    match (<LvalueRef<Const<P>>>::bind(
                        (Rc::new(RefCell::new(P { x: 1 }))).as_pointer()
                    ),)
                    {
                        (__tmp_49,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_50,
                                    (__tmp_50.as_pointer())
                                        .write(CxxVector::begin((p.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_51,
                                    (__tmp_51.as_pointer())
                                        .write(CxxVector::end((p.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_49.as_pointer()).clone())
                                        .bind_lvalue_const()
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_48.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_52,
                    Addition::addition(
                        (__tmp_52.as_pointer()),
                        (temporary!(
                            __tmp_53,
                            (__tmp_53.as_pointer())
                                .write(CxxVector::begin((p.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        ((Rc::new(RefCell::new(1_isize))).as_pointer())
                            .bind_parameter_object()
                            .as_pointer()
                            .bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    ({ find_and_fill_scalars_0() });
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        __return.write(
            ({
                Self::operator_eq(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        );
    }
}
impl IsNothrowMoveConstructible for P {
    type Type = TrueType;
}
impl IsCopyConstructible for P {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}

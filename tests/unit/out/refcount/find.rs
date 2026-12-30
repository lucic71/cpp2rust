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
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
    }
}
pub fn find_and_fill_scalars_0() {
    let mut x: i32 = 6;
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it =
                (temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_1 = Rc::new(RefCell::new((v).end())))).bind_parameter_object();
            let __value = <i32>::reference_from((x));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        }
    };
    (v).element((2_usize)).write(1);
    x = 1;
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_2, {
                    let __it = (temporary!(__tmp_3 = Rc::new(RefCell::new((v).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_4 = Rc::new(RefCell::new((v).end()))))
                        .bind_parameter_object();
                    let __value = <i32>::reference_from((x));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_2.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_5, {
                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                    Addition::addition(
                        (__tmp_5.as_pointer()),
                        (temporary!(__tmp_6 = Rc::new(RefCell::new((v).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_7, {
                    let __it = (temporary!(__tmp_8 = Rc::new(RefCell::new((v).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_9 = Rc::new(RefCell::new((v).end()))))
                        .bind_parameter_object();
                    let __value = <i32>::reference_from(((v).element((3_usize)).read()));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_7.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));
    CxxVector::push_back((&mut v), (1));
    CxxVector::push_back((&mut v), (2));
    CxxVector::push_back((&mut v), (3));
    let v_begin: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    let v_end: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_10,
                Constructor::construct(
                    (__tmp_10.as_pointer()),
                    ((v_begin.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_11,
                Constructor::construct(
                    (__tmp_11.as_pointer()),
                    ((v_end.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __value = <i32>::reference_from((2));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) && !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                __value.clone(),
            ) {
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
            Constructor::construct((it.clone()), (__it.as_pointer().bind_rvalue(),));
        }
    });
    let mut v_result_true: bool = {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (temporary!(__tmp_12 = Rc::new(RefCell::new((v).end())))).bind_lvalue_const(),
        )
    };
    let m: Value<Map<i32, CxxPair<i32, f64>>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_14 = Rc::new(RefCell::new(1))),) {
            (__tmp_13,) => ({ (*m.borrow_mut()).subscript_move((__tmp_13), || 0_f64) }),
        }
        .write(1_f64)
    };
    {
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_16 = Rc::new(RefCell::new(2))),) {
            (__tmp_15,) => ({ (*m.borrow_mut()).subscript_move((__tmp_15), || 0_f64) }),
        }
        .write(2_f64)
    };
    {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_18 = Rc::new(RefCell::new(3))),) {
            (__tmp_17,) => ({ (*m.borrow_mut()).subscript_move((__tmp_17), || 0_f64) }),
        }
        .write(3_f64)
    };
    let m_begin: Value<BidirectionalIterator<CxxPair<i32, f64>>> =
        Rc::new(RefCell::new(Map::begin((m.as_pointer()))));
    let m_end: Value<BidirectionalIterator<CxxPair<i32, f64>>> =
        Rc::new(RefCell::new(Map::end((m.as_pointer()))));
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer()).bind_lvalue_const(),
        (m_end.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(__tmp_19, {
                        let __it = (temporary!(__tmp_20 = Rc::new(RefCell::new((v).begin()))))
                            .bind_parameter_object();
                        let __last = (temporary!(__tmp_21 = Rc::new(RefCell::new((v).begin()))))
                            .bind_parameter_object();
                        let __value = <i32>::reference_from((2));
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            __value.clone(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        Constructor::construct(
                            (__tmp_19.as_pointer()),
                            (__it.as_pointer().bind_rvalue(),),
                        );
                    }))
                    .bind_lvalue_const(),
                    ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_lvalue_const()
                )))
        )
    };
    object!(mut w, (CxxVector<i32>), |w| CxxVector::construct(
        (w),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_22, {
                    let __it = (temporary!(__tmp_23, {
                        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                        Addition::addition(
                            (__tmp_23.as_pointer()),
                            (temporary!(__tmp_24 = Rc::new(RefCell::new((w).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_parameter_object();
                    let __last = (temporary!(__tmp_25 = Rc::new(RefCell::new((w).end()))))
                        .bind_parameter_object();
                    let __value = <i32>::reference_from((4));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_22.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_26, {
                    let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                    Addition::addition(
                        (__tmp_26.as_pointer()),
                        (temporary!(__tmp_27 = Rc::new(RefCell::new((w).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_28, {
                    let __it = (temporary!(__tmp_29, {
                        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                        Addition::addition(
                            (__tmp_29.as_pointer()),
                            (temporary!(__tmp_30 = Rc::new(RefCell::new((w).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_parameter_object();
                    let __last = (temporary!(__tmp_31 = Rc::new(RefCell::new((w).end()))))
                        .bind_parameter_object();
                    let __value = <i32>::reference_from((1));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_28.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((w).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_32, {
                    let __it = (temporary!(__tmp_33, {
                        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                        Addition::addition(
                            (__tmp_33.as_pointer()),
                            (temporary!(__tmp_34 = Rc::new(RefCell::new((w).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_parameter_object();
                    let __last = (temporary!(__tmp_35, {
                        let __n: Value<isize> = Rc::new(RefCell::new((4_isize)));
                        Addition::addition(
                            (__tmp_35.as_pointer()),
                            (temporary!(__tmp_36 = Rc::new(RefCell::new((w).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_parameter_object();
                    let __value = <i32>::reference_from((5));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_32.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_37, {
                    let __n: Value<isize> = Rc::new(RefCell::new((4_isize)));
                    Addition::addition(
                        (__tmp_37.as_pointer()),
                        (temporary!(__tmp_38 = Rc::new(RefCell::new((w).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    object!(mut p, (CxxVector<P>), |p| CxxVector::construct(
        (p),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                P { x: 0 },
                P { x: 1 },
                P { x: 2 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_40: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_39,
                    ({
                        temporary!(__tmp_42 = Rc::new(RefCell::new(P { x: 1 })));
                        {
                            let __it = (temporary!(__tmp_40 = Rc::new(RefCell::new((p).begin()))))
                                .bind_parameter_object();
                            let __last = (temporary!(__tmp_41 = Rc::new(RefCell::new((p).end()))))
                                .bind_parameter_object();
                            let __value =
                                <P>::reference_from((__tmp_42.as_pointer()).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_39.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }
                    })
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_43, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_43.as_pointer()),
                        (temporary!(__tmp_44 = Rc::new(RefCell::new((p).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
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
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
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
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}

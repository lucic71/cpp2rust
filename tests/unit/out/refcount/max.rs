extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static xs_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
);
pub fn size_of_2(mut i: i32) -> usize {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return ((i * 3) as usize);
}
pub fn pick_3(mut i: i32) -> LvalueRef<i32> {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return <LvalueRef<i32>>::bind(
        decay_copy(xs_1.with(|v| v.as_pointer()).bind_lvalue()).offset(i),
    );
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Bag {
    #[offset(0)]
    pub n: i32,
}
impl Bag {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, n).write(n);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Bag>>) {
        field!(this, n).write(o.with(|__s| __s.n));
        (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn operator_lt_4(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    return ({ a.with(|__s| __s.n) } < { b.with(|__s| __s.n) });
}
pub fn make_5(__return: Ptr<Bag>, mut n: i32) {
    Bag::constructor_1(__return.clone(), n);
    return;
}
pub fn clamp_6(x: i32, lo: i32, hi: i32) -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    let lo: Value<i32> = Rc::new(RefCell::new(lo));
    let hi: Value<i32> = Rc::new(RefCell::new(hi));
    return ({
        let __a = (({
            let __a = (x.as_pointer()).bind_lvalue_const().as_pointer();
            let __b = (lo.as_pointer()).bind_lvalue_const().as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer();
        let __b = (hi.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __b.clone().bind_lvalue_const(),
            __a.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
}
pub fn larger_7(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    return (({
        let __a = ((a.as_pointer()).clone()).bind_lvalue_const().as_pointer();
        let __b = ((b.as_pointer()).clone()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __a.clone().bind_lvalue_const(),
            __b.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .clone())
    .bind_lvalue_const();
}
pub fn max_references_8() {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let r: LvalueRef<Const<i32>> = (({
        let __a = (a.as_pointer()).bind_lvalue_const().as_pointer();
        let __b = (b.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __a.clone().bind_lvalue_const(),
            __b.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .clone())
    .bind_lvalue_const();
    (*b.borrow_mut()) = 9;
    assert!(((r.read()) == 9));
    let mut p: Ptr<i32> = (({
        let __a = (a.as_pointer()).bind_lvalue_const().as_pointer();
        let __b = (b.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __b.clone().bind_lvalue_const(),
            __a.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .as_pointer());
    (*a.borrow_mut()) = -4_i32;
    assert!(
        (((p.read()) == -4_i32)
            && ((({
                larger_7(
                    <LvalueRef<Const<i32>>>::bind(a.as_pointer()),
                    <LvalueRef<Const<i32>>>::bind(b.as_pointer()),
                )
            })
            .as_pointer())
                == (b.as_pointer())))
    );
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_1 = Rc::new(RefCell::new(5)));
                ((match (<LvalueRef<Const<i32>>>::bind(
                    ({ Rc::new(RefCell::new((*i.borrow_mut()).postfix_inc())) }).as_pointer(),
                ),)
                {
                    (__tmp_0,) => {
                        let __a = ((__tmp_0.as_pointer()).clone())
                            .bind_lvalue_const()
                            .as_pointer();
                        let __b = (__tmp_1.as_pointer()).bind_lvalue_const().as_pointer();
                        if LessThanComparable::is_less(
                            __a.clone().bind_lvalue_const(),
                            __b.clone().bind_lvalue_const(),
                        ) {
                            __b.bind_lvalue_const()
                        } else {
                            __a.bind_lvalue_const()
                        }
                    }
                })
                .as_pointer()
                .read())
            } == 5)
                && ((*i.borrow()) == 1))
        )
    };
}
thread_local!(
    pub static less_calls_9: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Reversed {
    #[offset(0)]
    pub n: i32,
}
impl Reversed {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = this.as_pointer();
        (*less_calls_9.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.n) } > { o.with(|__s| __s.n) });
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Reversed>>) -> bool {
        let this = this.as_pointer();
        return ({ this.with(|__s| __s.n) } == { o.with(|__s| __s.n) });
    }
}
pub type Level = i32;
pub const Level_kLow: Level = 0;
pub const Level_kHigh: Level = 1;
pub fn max_arrays_10() {
    let a: Value<CxxArray<Reversed, 2>> = {
        temporary!(__tmp_2: Value<Box<[ Reversed ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(
                __tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([
                    Reversed { n: 1 },
                    Reversed { n: 2 },
                ])))
            ))
            .bind_rvalue()
            .as_pointer()
            .with_mut(std::mem::take),
        }))
    };
    let b: Value<CxxArray<Reversed, 2>> = {
        temporary!(__tmp_3: Value<Box<[ Reversed ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(
                __tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([
                    Reversed { n: 1 },
                    Reversed { n: 3 },
                ])))
            ))
            .bind_rvalue()
            .as_pointer()
            .with_mut(std::mem::take),
        }))
    };
    object!(largest, (CxxArray<Reversed, 2>), |largest| {
        (largest.clone()).write(ZeroInitialization::zero_init());
        let __p: Ptr<Reversed> = CxxArray::data(&(largest.clone()));
        let __from: Ptr<Reversed> = CxxArray::data(
            &(({
                let __a = (a.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (b.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer(),
        );
        for __i in 0..2 {
            Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_lvalue_const(),));
        }
    });
    assert!(
        (((CxxArray::data(&(largest.as_pointer()).bind_lvalue().as_pointer())
            .offset((1_usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.n)
            == 2)
            && (less_calls_9.with(|rc| *rc.borrow()) == 4))
    );
    assert!(
        ((CxxArray::data(
            &(({
                let __a = (a.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (b.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __b.clone().bind_lvalue_const(),
                    __a.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
        )
        .offset((1_usize))
        .bind_lvalue_const())
        .as_pointer()
        .with(|__s| __s.n)
            == 3)
    );
    let c: Value<CxxArray<i32, 2>> = {
        temporary!(__tmp_4: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(__tmp_4 = Rc::new(RefCell::new(Box::<[_]>::from([1, 5,])))))
                .bind_rvalue()
                .as_pointer()
                .with_mut(std::mem::take),
        }))
    };
    let d: Value<CxxArray<i32, 2>> = {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(__tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([1, 7,])))))
                .bind_rvalue()
                .as_pointer()
                .with_mut(std::mem::take),
        }))
    };
    assert!(
        (((CxxArray::data(
            &(({
                let __a = (c.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (d.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
        )
        .offset((1_usize))
        .bind_lvalue_const()
        .read())
            == 7)
            && ((CxxArray::data(
                &(({
                    let __a = (c.as_pointer()).bind_lvalue_const().as_pointer();
                    let __b = (d.as_pointer()).bind_lvalue_const().as_pointer();
                    if LessThanComparable::is_less(
                        __b.clone().bind_lvalue_const(),
                        __a.clone().bind_lvalue_const(),
                    ) {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_pointer())
                .bind_lvalue_const()
                .as_pointer()
            )
            .offset((1_usize))
            .bind_lvalue_const()
            .read())
                == 5))
    );
    assert!(
        ((((((is_lt(array_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (is_gt(array_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (is_lteq(array_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))) && (is_gteq(array_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!(Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))))
    );
    object!(e, (CxxPair<Reversed, i32>), |e| {
        <Reversed as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((e.clone()), first),
            Reversed { n: 1 },
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((e.clone()), second), 1)
    });
    object!(f, (CxxPair<Reversed, i32>), |f| {
        <Reversed as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((f.clone()), first),
            Reversed { n: 2 },
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((f.clone()), second), 0)
    });
    assert!(
        (((({
            let __a = (e.as_pointer()).bind_lvalue_const().as_pointer();
            let __b = (f.as_pointer()).bind_lvalue_const().as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_pointer()
        .with(|__s| __s.first.n)
            == 1)
            && (LessThanComparable::is_less(
                (f.as_pointer()).bind_lvalue_const(),
                (e.as_pointer()).bind_lvalue_const()
            )))
            && (NotEqualComparable::is_not_equal(
                (e.as_pointer()).bind_lvalue_const(),
                (f.as_pointer()).bind_lvalue_const()
            )))
    );
    let low: Value<Level> = Rc::new(RefCell::new(Level_kLow));
    let high: Value<Level> = Rc::new(RefCell::new(Level_kHigh));
    assert!(
        (({
            let __a = (low.as_pointer()).bind_lvalue_const().as_pointer();
            let __b = (high.as_pointer()).bind_lvalue_const().as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        }
        .read())
            == Level_kHigh)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let x2: Value<i32> = Rc::new(RefCell::new(2));
    let x3: Value<i32> = Rc::new(RefCell::new(10));
    let x4: Value<i32> = Rc::new(RefCell::new(20));
    let mut p1: Ptr<i32> = (x1.as_pointer());
    let mut p2: Ptr<i32> = (x2.as_pointer());
    let mut r1: i32 = ({
        let __a = (x1.as_pointer()).bind_lvalue_const().as_pointer();
        let __b = (x2.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __a.clone().bind_lvalue_const(),
            __b.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r2: i32 = ({
        let __a = (x3.as_pointer()).bind_lvalue_const().as_pointer();
        let __b = (x4.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __b.clone().bind_lvalue_const(),
            __a.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r3: i32 = ({
        let __a = ((p1).clone()).bind_lvalue_const().as_pointer();
        let __b = (x2.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __a.clone().bind_lvalue_const(),
            __b.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r4: i32 = ({
        let __a = ((p2).clone()).bind_lvalue_const().as_pointer();
        let __b = (x3.as_pointer()).bind_lvalue_const().as_pointer();
        if LessThanComparable::is_less(
            __b.clone().bind_lvalue_const(),
            __a.clone().bind_lvalue_const(),
        ) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    }
    .read());
    let mut r5: i32 = {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new(30)));
            temporary!(__tmp_7 = Rc::new(RefCell::new(40)));
            (({
                let __a = (__tmp_6.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (__tmp_7.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer()
            .read())
        }
    };
    assert!((((((r1 + r2) + r3) + r4) + r5) == 56));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 7, 7, 3])));
    object!(max, (Ptr<i32>), |max| {
        temporary!(__tmp_8: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_8 = Rc::new(RefCell::new(decay_copy(values.as_pointer().bind_lvalue())))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    decay_copy(values.as_pointer().bind_lvalue()).offset((4) as isize)
                ))
            ))
            .bind_parameter_object();
            object!(__best, Ptr<i32>, |__this| Constructor::construct(
                __this,
                (__it.as_pointer().bind_lvalue_const(),)
            ));
            if NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    if LessThanComparable::is_less(
                        Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    ) {
                        CopyAssignable::copy_assign(
                            __best.as_pointer().bind_lvalue(),
                            __it.as_pointer().bind_lvalue_const(),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
            }
            Constructor::construct((max.clone()), (__best.as_pointer().bind_rvalue(),));
        }
    });
    assert!(
        ({
            ({ (*max.borrow()).clone() } == {
                decay_copy(values.as_pointer().bind_lvalue()).offset((1) as isize)
            })
        })
    );
    assert!(
        ((({
            let __a = (({ pick_3(0) }).as_pointer())
                .bind_lvalue_const()
                .as_pointer();
            let __b = (({ pick_3(1) }).as_pointer())
                .bind_lvalue_const()
                .as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        }
        .read())
            == 2)
            && (calls_0.with(|rc| *rc.borrow()) == 2))
    );
    assert!(
        ((({
            let __a = (({ pick_3(1) }).as_pointer())
                .bind_lvalue_const()
                .as_pointer();
            let __b = (({ pick_3(0) }).as_pointer())
                .bind_lvalue_const()
                .as_pointer();
            if LessThanComparable::is_less(
                __b.clone().bind_lvalue_const(),
                __a.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        }
        .read())
            == 1)
            && (calls_0.with(|rc| *rc.borrow()) == 4))
    );
    calls_0.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_11: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((match (
                <LvalueRef<Const<Bag>>>::bind(temporary!(
                    __tmp_11,
                    ({ make_5(__tmp_11.as_pointer(), 1,) })
                )),
                <LvalueRef<Const<Bag>>>::bind(temporary!(
                    __tmp_13,
                    ({ make_5(__tmp_13.as_pointer(), 2,) })
                )),
            ) {
                (__tmp_10, __tmp_12) => {
                    {
                        let __a = ((__tmp_10.as_pointer()).clone())
                            .bind_lvalue_const()
                            .as_pointer();
                        let __b = ((__tmp_12.as_pointer()).clone())
                            .bind_lvalue_const()
                            .as_pointer();
                        if LessThanComparable::is_less(
                            __a.clone().bind_lvalue_const(),
                            __b.clone().bind_lvalue_const(),
                        ) {
                            __b.bind_lvalue_const()
                        } else {
                            __a.bind_lvalue_const()
                        }
                    }
                }
            })
            .as_pointer()
            .with(|__s| __s.n)
                == 2)
                && ((match (
                    <LvalueRef<Const<Bag>>>::bind(temporary!(
                        __tmp_15,
                        ({ make_5(__tmp_15.as_pointer(), 1,) })
                    )),
                    <LvalueRef<Const<Bag>>>::bind(temporary!(
                        __tmp_17,
                        ({ make_5(__tmp_17.as_pointer(), 2,) })
                    )),
                ) {
                    (__tmp_14, __tmp_16) => {
                        {
                            let __a = ((__tmp_14.as_pointer()).clone())
                                .bind_lvalue_const()
                                .as_pointer();
                            let __b = ((__tmp_16.as_pointer()).clone())
                                .bind_lvalue_const()
                                .as_pointer();
                            if LessThanComparable::is_less(
                                __b.clone().bind_lvalue_const(),
                                __a.clone().bind_lvalue_const(),
                            ) {
                                __b.bind_lvalue_const()
                            } else {
                                __a.bind_lvalue_const()
                            }
                        }
                    }
                })
                .as_pointer()
                .with(|__s| __s.n)
                    == 1))
        )
    };
    assert!((calls_0.with(|rc| *rc.borrow()) == 0));
    let mut largest: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                {
                    temporary!(__tmp_19: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_20: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    largest = (({
                        temporary!(__tmp_20 = Rc::new(RefCell::new((largest as u64))));
                        ((match (<LvalueRef<Const<u64>>>::bind(temporary!(
                            __tmp_19 = Rc::new(RefCell::new((({ size_of_2(i,) }) as u64)))
                        )),)
                        {
                            (__tmp_18,) => {
                                let __a = (__tmp_20.as_pointer()).bind_lvalue_const().as_pointer();
                                let __b = ((__tmp_18.as_pointer()).clone())
                                    .bind_lvalue_const()
                                    .as_pointer();
                                if LessThanComparable::is_less(
                                    __a.clone().bind_lvalue_const(),
                                    __b.clone().bind_lvalue_const(),
                                ) {
                                    __b.bind_lvalue_const()
                                } else {
                                    __a.bind_lvalue_const()
                                }
                            }
                        })
                        .as_pointer()
                        .read())
                    }) as usize)
                };
            }
            i.prefix_inc();
        }
    }
    assert!(((largest == 6_usize) && (calls_0.with(|rc| *rc.borrow()) == 3)));
    assert!(((({ clamp_6(7, 0, 5,) }) == 5) && (({ clamp_6(-3_i32, 0, 5,) }) == 0)));
    ({ max_references_8() });
    ({ max_arrays_10() });
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(
            ({
                Self::operator_lt(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        );
    }
}
impl IsThreeWayComparable for Reversed {
    type Type = FalseType;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Reversed {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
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
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(
            ({
                operator_lt_4(
                    ((a).clone()).bind_lvalue_const(),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Reversed {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Reversed {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = xs_1.with(|_| ());
    let _ = less_calls_9.with(|_| ());
}

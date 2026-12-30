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
#[derive(TypeTraits)]
#[is_copy_constructible]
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
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new(30)));
            temporary!(__tmp_1 = Rc::new(RefCell::new(40)));
            (({
                let __a = (__tmp_0.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (__tmp_1.as_pointer()).bind_lvalue_const().as_pointer();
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
        temporary!(__tmp_2: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_2 = Rc::new(RefCell::new(decay_copy(values.as_pointer().bind_lvalue())))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_3 = Rc::new(RefCell::new(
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
        temporary!(__tmp_5: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<Bag > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((match (
                <LvalueRef<Const<Bag>>>::bind(temporary!(
                    __tmp_5,
                    ({ make_5(__tmp_5.as_pointer(), 1,) })
                )),
                <LvalueRef<Const<Bag>>>::bind(temporary!(
                    __tmp_7,
                    ({ make_5(__tmp_7.as_pointer(), 2,) })
                )),
            ) {
                (__tmp_4, __tmp_6) => {
                    {
                        let __a = ((__tmp_4.as_pointer()).clone())
                            .bind_lvalue_const()
                            .as_pointer();
                        let __b = ((__tmp_6.as_pointer()).clone())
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
                        __tmp_9,
                        ({ make_5(__tmp_9.as_pointer(), 1,) })
                    )),
                    <LvalueRef<Const<Bag>>>::bind(temporary!(
                        __tmp_11,
                        ({ make_5(__tmp_11.as_pointer(), 2,) })
                    )),
                ) {
                    (__tmp_8, __tmp_10) => {
                        {
                            let __a = ((__tmp_8.as_pointer()).clone())
                                .bind_lvalue_const()
                                .as_pointer();
                            let __b = ((__tmp_10.as_pointer()).clone())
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
                    temporary!(__tmp_13: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_14: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    largest = (({
                        temporary!(__tmp_14 = Rc::new(RefCell::new((largest as u64))));
                        ((match (<LvalueRef<Const<u64>>>::bind(temporary!(
                            __tmp_13 = Rc::new(RefCell::new((({ size_of_2(i,) }) as u64)))
                        )),)
                        {
                            (__tmp_12,) => {
                                let __a = (__tmp_14.as_pointer()).bind_lvalue_const().as_pointer();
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
    return 0;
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
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = xs_1.with(|_| ());
}

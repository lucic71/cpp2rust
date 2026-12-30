extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Elem {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[byte_size(16)]
    #[array_len(4)]
    pub hist: Box<[i32]>,
    #[offset(24)]
    #[byte_size(24)]
    pub coeffs: CxxVector<i16>,
}
impl Elem {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Elem>>) {
        field!(this, id).write(_a0.with(|__s| __s.id));
        field!(this, hist).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).hist[(__i) as usize],
        )));
        Constructor::construct(
            (field_ptr!(this, coeffs)),
            ((field_ptr!(_a0.as_pointer(), coeffs)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Elem>) {
        field!(this, id).write({ (*_a0.upgrade().deref()).id });
        field!(this, hist).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).hist[(__i) as usize],
        )));
        Constructor::construct(
            (field_ptr!(this, coeffs)),
            ((field_ptr!(_a0.as_pointer(), coeffs)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write(0_i32);
        field!(this, hist).write((0..4).map(|_| 0_i32).collect::<Box<[i32]>>());
        Constructor::construct((field_ptr!(this, coeffs)), ());
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct State {
    #[offset(0)]
    pub count: i32,
    #[offset(4)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub grid: Box<[Box<[i32]>]>,
    #[offset(28)]
    #[byte_size(12)]
    pub arr: CxxArray<i32, 3>,
    #[offset(40)]
    #[byte_size(24)]
    pub elems: CxxVector<Elem>,
    #[offset(64)]
    #[byte_size(24)]
    pub rows: CxxVector<CxxVector<i32>>,
}
impl State {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<State>>) {
        field!(this, count).write(_a0.with(|__s| __s.count));
        field!(this, grid).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| {
                Box::<[_]>::from(std::array::from_fn::<_, 3, _>(|__i2: usize| {
                    (*_a0.upgrade().deref()).grid[(__i) as usize][(__i2) as usize]
                }))
            },
        )));
        {
            (field_ptr!(this, arr)).write(ZeroInitialization::zero_init());
            let __p: Ptr<i32> = CxxArray::data(&(field_ptr!(this, arr)));
            let __from: Ptr<i32> = CxxArray::data(
                &(field_ptr!(_a0.as_pointer(), arr))
                    .bind_lvalue_const()
                    .as_pointer(),
            );
            for __i in 0..3 {
                Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_lvalue_const(),));
            }
        };
        Constructor::construct(
            (field_ptr!(this, elems)),
            ((field_ptr!(_a0.as_pointer(), elems)).bind_lvalue_const(),),
        );
        Constructor::construct(
            (field_ptr!(this, rows)),
            ((field_ptr!(_a0.as_pointer(), rows)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<State>) {
        field!(this, count).write({ (*_a0.upgrade().deref()).count });
        field!(this, grid).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| {
                Box::<[_]>::from(std::array::from_fn::<_, 3, _>(|__i2: usize| {
                    (*_a0.upgrade().deref()).grid[(__i) as usize][(__i2) as usize]
                }))
            },
        )));
        {
            (field_ptr!(this, arr)).write(ZeroInitialization::zero_init());
            let __p: Ptr<i32> = CxxArray::data(&(field_ptr!(this, arr)));
            let __from: Ptr<i32> = CxxArray::data(
                &(field_ptr!(_a0.as_pointer(), arr))
                    .bind_rvalue()
                    .as_pointer(),
            );
            for __i in 0..3 {
                Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_rvalue(),));
            }
        };
        Constructor::construct(
            (field_ptr!(this, elems)),
            ((field_ptr!(_a0.as_pointer(), elems)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, rows)),
            ((field_ptr!(_a0.as_pointer(), rows)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, count).write(0_i32);
        field!(this, grid).write(
            (0..2)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        );
        {
            (field_ptr!(this, arr)).write(ZeroInitialization::zero_init());
            Constructor::construct((field_ptr!(this, arr)), ())
        };
        Constructor::construct((field_ptr!(this, elems)), ());
        Constructor::construct((field_ptr!(this, rows)), ());
    }
}
pub fn sum_0(mut p: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(p, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn fill_1(mut s: Ptr<State>) {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 3) {
                        'for_body: {
                            index!(index!(field!(s, grid), i), j).write(((i * 3) + j));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    (CxxArray::data(&(field_ptr!(s, arr)).bind_lvalue().as_pointer())
        .offset((1_usize))
        .bind_lvalue())
    .as_pointer()
    .write(7);
    CxxVector::resize((field_ptr!(s, elems)).bind_lvalue(), (3_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                field!(
                    (CxxVector::element((field_ptr!(s, elems)).bind_lvalue(), (i as usize)))
                        .as_pointer(),
                    id
                )
                .write(i);
                array_elem!(
                    (CxxVector::element((field_ptr!(s, elems)).bind_lvalue(), (i as usize)))
                        .as_pointer(),
                    hist,
                    i
                )
                .write((10 * i));
                CxxVector::resize_value(
                    (field_ptr!(
                        (CxxVector::element((field_ptr!(s, elems)).bind_lvalue(), (i as usize)))
                            .as_pointer(),
                        coeffs
                    ))
                    .bind_lvalue(),
                    (4_usize),
                    ((Rc::new(RefCell::new((i as i16)))).as_pointer()).bind_lvalue_const(),
                );
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (field_ptr!(s, rows)).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        decay_copy(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).as_pointer())
                                .bind_lvalue_const()
                        ),
                        3
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            ))
            .bind_rvalue(),
        )
    };
}
thread_local!(
    pub static copies_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copy_assigns_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static move_assigns_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Counted>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Counted>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Counted {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Counted>>) -> LvalueRef<Counted> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<Counted>>::bind((this).clone());
    }
}
impl MoveAssignable for Counted {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Counted>) -> LvalueRef<Counted> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_5.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<Counted>>::bind((this).clone());
    }
}
impl Default for Counted {
    fn default() -> Self {
        { Counted { v: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, (State), |s| {
        (field_ptr!(s.clone(), count)).write(0_i32);
        (field_ptr!(s.clone(), grid)).write(
            (0..2)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        );
        (field_ptr!(s.clone(), arr)).write(CxxArray {
            elems: Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| 0_i32)),
        });
        Constructor::construct((field_ptr!(s.clone(), elems)), ());
        Constructor::construct((field_ptr!(s.clone(), rows)), ());
    });
    ({ fill_1((s.as_pointer())) });
    assert!(
        ({
            ((*s.borrow()).grid[(1) as usize][(2) as usize] == 5)
                && (({
                    sum_0(
                        decay_copy(
                            decay_copy(field_ptr!(s.as_pointer(), grid).bind_lvalue())
                                .offset(1)
                                .bind_lvalue(),
                        ),
                        3,
                    )
                }) == 12)
        })
    );
    assert!(
        ((CxxArray::data(&(field_ptr!(s.as_pointer(), arr)).bind_lvalue().as_pointer())
            .offset((1_usize))
            .bind_lvalue()
            .read())
            == 7)
    );
    let mut e: Ptr<Elem> =
        ((CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (2_usize)))
            .as_pointer());
    let mut h: Ptr<i32> = decay_copy(field_ptr!(e, hist).bind_lvalue());
    let mut c: Ptr<i16> =
        ((CxxVector::element((field_ptr!(e, coeffs)).bind_lvalue(), (1_usize))).as_pointer());
    let mut id: Ptr<i32> = (field_ptr!(
        (CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (1_usize)))
            .as_pointer(),
        id
    ));
    {
        let mut k: i32 = 0;
        'loop_: while (k < 4) {
            'for_body: {
                {
                    elem!(h, k).with_mut(|__v| *__v = *__v + k)
                };
            }
            k.prefix_inc();
        }
    }
    c.write({ (((c.read()) as i32) + 5) as i16 });
    id.write(11);
    (*s.borrow_mut()).count = 3;
    assert!(
        ((({
            sum_0(
                decay_copy(
                    field_ptr!(
                        (CxxVector::element(
                            (field_ptr!(s.as_pointer(), elems)).bind_lvalue(),
                            (2_usize)
                        ))
                        .as_pointer(),
                        hist
                    )
                    .bind_lvalue(),
                ),
                4,
            )
        }) == 26)
            && (((CxxVector::element(
                (field_ptr!(
                    (CxxVector::element(
                        (field_ptr!(s.as_pointer(), elems)).bind_lvalue(),
                        (2_usize)
                    ))
                    .as_pointer(),
                    coeffs
                ))
                .bind_lvalue(),
                (1_usize)
            )
            .read()) as i32)
                == 7))
    );
    assert!(
        (((CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.id)
            == 11)
            && ({ h.offset((3) as isize) } == {
                (decay_copy(
                    field_ptr!(
                        (CxxVector::element(
                            (field_ptr!(s.as_pointer(), elems)).bind_lvalue(),
                            (2_usize)
                        ))
                        .as_pointer(),
                        hist
                    )
                    .bind_lvalue(),
                )
                .offset((3) as isize))
            }))
    );
    let mut row: Ptr<i32> = ((CxxVector::element(
        ((CxxVector::element((field_ptr!(s.as_pointer(), rows)).bind_lvalue(), (0_usize)))
            .as_pointer())
        .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer());
    elem!(row, 2).write(9);
    assert!(
        ((CxxVector::element(
            ((CxxVector::element((field_ptr!(s.as_pointer(), rows)).bind_lvalue(), (0_usize)))
                .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .read())
            == 9)
    );
    object!(
        t,
        State::constructor_2(<LvalueRef<Const<State>>>::bind(s.as_pointer()))
    );
    array_elem!(
        (CxxVector::element((field_ptr!(t.as_pointer(), elems)).bind_lvalue(), (2_usize)))
            .as_pointer(),
        hist,
        0
    )
    .write(100);
    (*t.borrow_mut()).grid[(0) as usize][(0) as usize] = 100;
    (CxxVector::element(
        ((CxxVector::element((field_ptr!(t.as_pointer(), rows)).bind_lvalue(), (0_usize)))
            .as_pointer())
        .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer()
    .write(100);
    assert!(
        ({
            (((array_elem!(
                (CxxVector::element((field_ptr!(s.as_pointer(), elems)).bind_lvalue(), (2_usize)))
                    .as_pointer(),
                hist,
                0
            )
            .read())
                == 0)
                && ((*s.borrow()).grid[(0) as usize][(0) as usize] == 0))
                && ((CxxVector::element(
                    ((CxxVector::element(
                        (field_ptr!(s.as_pointer(), rows)).bind_lvalue(),
                        (0_usize),
                    ))
                    .as_pointer())
                    .bind_lvalue(),
                    (0_usize),
                )
                .read())
                    == 1)
        })
    );
    assert!(
        (((CxxVector::element(
            (field_ptr!(
                (CxxVector::element((field_ptr!(t.as_pointer(), elems)).bind_lvalue(), (2_usize)))
                    .as_pointer(),
                coeffs
            ))
            .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == 7)
    );
    let mut p: Ptr<State> = (t.as_pointer());
    let __rhs = ({ (*p.upgrade().deref()).grid[(1) as usize][(1) as usize] } + {
        (CxxArray::data(&(field_ptr!(p, arr)).bind_lvalue().as_pointer())
            .offset((1_usize))
            .bind_lvalue()
            .read())
    });
    array_elem!(
        (CxxVector::element((field_ptr!(p, elems)).bind_lvalue(), (0_usize))).as_pointer(),
        hist,
        3
    )
    .write(__rhs);
    assert!(
        ((array_elem!(
            (CxxVector::element((field_ptr!(t.as_pointer(), elems)).bind_lvalue(), (0_usize)))
                .as_pointer(),
            hist,
            3
        )
        .read())
            == 11)
    );
    CxxVector::push_back(
        (field_ptr!(p, elems)).bind_lvalue(),
        ((CxxVector::element((field_ptr!(p, elems)).bind_lvalue(), (2_usize))).as_pointer())
            .bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::size((field_ptr!(p, elems)).bind_lvalue_const()) == 4_usize)
            && ((array_elem!(
                (CxxVector::element((field_ptr!(p, elems)).bind_lvalue(), (3_usize))).as_pointer(),
                hist,
                0
            )
            .read())
                == 100))
    );
    object!(elems, (CxxVector<Elem>), |elems| Constructor::construct(
        (elems.clone()),
        ((2_usize),)
    ));
    let mut first: Ptr<Elem> =
        ((CxxVector::element((elems.as_pointer()).bind_lvalue(), (0_usize))).as_pointer());
    CxxVector::resize(
        (field_ptr!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            coeffs
        ))
        .bind_lvalue(),
        (2_usize),
    );
    (CxxVector::element(
        (field_ptr!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            coeffs
        ))
        .bind_lvalue(),
        (1_usize),
    ))
    .as_pointer()
    .write(4_i16);
    let __rhs = (((CxxVector::element(
        (field_ptr!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            coeffs
        ))
        .bind_lvalue(),
        (1_usize),
    )
    .read()) as i32)
        + 1);
    array_elem!(
        (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
        hist,
        2
    )
    .write(__rhs);
    assert!(
        (((array_elem!(
            (CxxVector::element((elems.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
            hist,
            2
        )
        .read())
            == 5)
            && ((array_elem!(first, hist, 2).read()) == 0))
    );
    object!(
        moved,
        State::constructor_3((((t.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(
        ({
            ((*moved.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*moved.borrow()).grid[(1) as usize][(2) as usize] == 5)
        })
    );
    assert!(
        (((CxxVector::size((field_ptr!(moved.as_pointer(), elems)).bind_lvalue_const())
            == 4_usize)
            && (CxxVector::empty((field_ptr!(t.as_pointer(), elems)).bind_lvalue_const())))
            && (CxxVector::empty((field_ptr!(t.as_pointer(), rows)).bind_lvalue_const())))
    );
    assert!(
        (((CxxArray::data(
            &(field_ptr!(moved.as_pointer(), arr))
                .bind_lvalue()
                .as_pointer()
        )
        .offset((1_usize))
        .bind_lvalue()
        .read())
            == 7)
            && ((CxxArray::data(&(field_ptr!(t.as_pointer(), arr)).bind_lvalue().as_pointer())
                .offset((1_usize))
                .bind_lvalue()
                .read())
                == 7))
    );
    object!(assigned, (State), |assigned| {
        (field_ptr!(assigned.clone(), count)).write(0_i32);
        (field_ptr!(assigned.clone(), grid)).write(
            (0..2)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        );
        (field_ptr!(assigned.clone(), arr)).write(CxxArray {
            elems: Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| 0_i32)),
        });
        Constructor::construct((field_ptr!(assigned.clone(), elems)), ());
        Constructor::construct((field_ptr!(assigned.clone(), rows)), ());
    });
    <State as MoveAssignable>::move_assign(
        LvalueRef::bind(assigned.as_pointer()),
        (((moved.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        ({
            ((*assigned.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*assigned.borrow()).grid[(1) as usize][(1) as usize] == 4)
        })
    );
    assert!(
        ((((CxxVector::element(
            (field_ptr!(
                (CxxVector::element(
                    (field_ptr!(assigned.as_pointer(), elems)).bind_lvalue(),
                    (2_usize)
                ))
                .as_pointer(),
                coeffs
            ))
            .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == 7)
            && (CxxVector::empty((field_ptr!(moved.as_pointer(), elems)).bind_lvalue_const())))
    );
    assert!(
        (((CxxArray::data(
            &(field_ptr!(assigned.as_pointer(), arr))
                .bind_lvalue()
                .as_pointer()
        )
        .offset((1_usize))
        .bind_lvalue()
        .read())
            == 7)
            && ((CxxArray::data(
                &(field_ptr!(moved.as_pointer(), arr))
                    .bind_lvalue()
                    .as_pointer()
            )
            .offset((1_usize))
            .bind_lvalue()
            .read())
                == 7))
    );
    let ca: Value<CxxArray<Counted, 3>> = Rc::new(RefCell::new(CxxArray {
        elems: Box::<[Counted]>::from(std::array::from_fn::<_, 3, _>(|_| {
            <Counted>::default_constructed()
        })),
    }));
    field!(
        (CxxArray::data(&(ca.as_pointer()).bind_lvalue().as_pointer())
            .offset((1_usize))
            .bind_lvalue())
        .as_pointer(),
        v
    )
    .write(5);
    object!(cb, (CxxArray<Counted, 3>), |cb| {
        (cb.clone()).write(ZeroInitialization::zero_init());
        let __p: Ptr<Counted> = CxxArray::data(&(cb.clone()));
        let __from: Ptr<Counted> = CxxArray::data(
            &(((ca.as_pointer()).bind_lvalue()).as_pointer())
                .bind_rvalue()
                .as_pointer(),
        );
        for __i in 0..3 {
            Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_rvalue(),));
        }
    });
    assert!(
        ((((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 0))
            && ((CxxArray::data(&(cb.as_pointer()).bind_lvalue().as_pointer())
                .offset((1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == 5))
            && ((CxxArray::data(&(ca.as_pointer()).bind_lvalue().as_pointer())
                .offset((1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == -1_i32))
    );
    object!(cc, (CxxArray<Counted, 3>), |cc| {
        (cc.clone()).write(ZeroInitialization::zero_init());
        let __p: Ptr<Counted> = CxxArray::data(&(cc.clone()));
        let __from: Ptr<Counted> =
            CxxArray::data(&(cb.as_pointer()).bind_lvalue_const().as_pointer());
        for __i in 0..3 {
            Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_lvalue_const(),));
        }
    });
    assert!(
        (((copies_2.with(|rc| *rc.borrow()) == 3)
            && ((CxxArray::data(&(cc.as_pointer()).bind_lvalue().as_pointer())
                .offset((1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == 5))
            && ((CxxArray::data(&(cb.as_pointer()).bind_lvalue().as_pointer())
                .offset((1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == 5))
    );
    assert!((3 == 3_usize));
    field!(
        (CxxArray::data(&(cc.as_pointer()).bind_lvalue().as_pointer())
            .offset((2_usize))
            .bind_lvalue())
        .as_pointer(),
        v
    )
    .write(8);
    {
        let __to: Ptr<Counted> = CxxArray::data(&(cb.as_pointer()).bind_lvalue().as_pointer());
        let __from: Ptr<Counted> =
            CxxArray::data(&(cc.as_pointer()).bind_lvalue_const().as_pointer());
        for __i in 0..3 {
            CopyAssignable::copy_assign(
                __to.offset(__i).bind_lvalue(),
                __from.offset(__i).bind_lvalue_const(),
            );
        }
        (cb.as_pointer()).bind_lvalue()
    };
    assert!(
        (((copy_assigns_4.with(|rc| *rc.borrow()) == 3)
            && (move_assigns_5.with(|rc| *rc.borrow()) == 0))
            && ((CxxArray::data(&(cb.as_pointer()).bind_lvalue().as_pointer())
                .offset((2_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == 8))
    );
    {
        let __to: Ptr<Counted> = CxxArray::data(&(ca.as_pointer()).bind_lvalue().as_pointer());
        let __from: Ptr<Counted> = CxxArray::data(
            &(((cb.as_pointer()).bind_lvalue()).as_pointer())
                .bind_rvalue()
                .as_pointer(),
        );
        for __i in 0..3 {
            MoveAssignable::move_assign(
                __to.offset(__i).bind_lvalue(),
                __from.offset(__i).bind_rvalue(),
            );
        }
        (ca.as_pointer()).bind_lvalue()
    };
    assert!(
        (((move_assigns_5.with(|rc| *rc.borrow()) == 3)
            && ((CxxArray::data(&(ca.as_pointer()).bind_lvalue().as_pointer())
                .offset((2_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == 8))
            && ((CxxArray::data(&(cb.as_pointer()).bind_lvalue().as_pointer())
                .offset((2_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
                == -1_i32))
    );
    assert!(
        (((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 3))
            && (copy_assigns_4.with(|rc| *rc.borrow()) == 3))
    );
    let va: Value<CxxArray<CxxVector<i32>, 2>> = Rc::new(RefCell::new(CxxArray {
        elems: Box::<[CxxVector<i32>]>::from(std::array::from_fn::<_, 2, _>(|_| {
            CxxVector::zero_init()
        })),
    }));
    let _dtor_va = DestroyGuard::new(&va);
    CxxVector::push_back_rvalue(
        ((CxxArray::data(&(va.as_pointer()).bind_lvalue().as_pointer())
            .offset((0_usize))
            .bind_lvalue())
        .as_pointer())
        .bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(vb, (CxxArray<CxxVector<i32>, 2>), |vb| {
        (vb.clone()).write(ZeroInitialization::zero_init());
        let __p: Ptr<CxxVector<i32>> = CxxArray::data(&(vb.clone()));
        let __from: Ptr<CxxVector<i32>> = CxxArray::data(
            &(((va.as_pointer()).bind_lvalue()).as_pointer())
                .bind_rvalue()
                .as_pointer(),
        );
        for __i in 0..2 {
            Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_rvalue(),));
        }
    });
    assert!(
        ((CxxVector::size(
            ((CxxArray::data(&(vb.as_pointer()).bind_lvalue().as_pointer())
                .offset((0_usize))
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 1_usize)
            && (CxxVector::empty(
                ((CxxArray::data(&(va.as_pointer()).bind_lvalue().as_pointer())
                    .offset((0_usize))
                    .bind_lvalue())
                .as_pointer())
                .bind_lvalue_const()
            )))
    );
    let vc: Value<CxxArray<CxxVector<i32>, 2>> = Rc::new(RefCell::new(CxxArray {
        elems: Box::<[CxxVector<i32>]>::from(std::array::from_fn::<_, 2, _>(|_| {
            CxxVector::zero_init()
        })),
    }));
    let _dtor_vc = DestroyGuard::new(&vc);
    {
        let __to: Ptr<CxxVector<i32>> =
            CxxArray::data(&(vc.as_pointer()).bind_lvalue().as_pointer());
        let __from: Ptr<CxxVector<i32>> = CxxArray::data(
            &(((vb.as_pointer()).bind_lvalue()).as_pointer())
                .bind_rvalue()
                .as_pointer(),
        );
        for __i in 0..2 {
            MoveAssignable::move_assign(
                __to.offset(__i).bind_lvalue(),
                __from.offset(__i).bind_rvalue(),
            );
        }
        (vc.as_pointer()).bind_lvalue()
    };
    assert!(
        ((CxxVector::size(
            ((CxxArray::data(&(vc.as_pointer()).bind_lvalue().as_pointer())
                .offset((0_usize))
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 1_usize)
            && (CxxVector::empty(
                ((CxxArray::data(&(vb.as_pointer()).bind_lvalue().as_pointer())
                    .offset((0_usize))
                    .bind_lvalue())
                .as_pointer())
                .bind_lvalue_const()
            )))
    );
    return 0;
}
impl IsNothrowMoveConstructible for Elem {
    type Type = TrueType;
}
impl IsCopyConstructible for Elem {
    type Type = TrueType;
}
impl Constructor<()> for Counted {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Counted::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Counted::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Elem::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<()> for Elem {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Elem::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Elem::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = copy_assigns_4.with(|_| ());
    let _ = move_assigns_5.with(|_| ());
}

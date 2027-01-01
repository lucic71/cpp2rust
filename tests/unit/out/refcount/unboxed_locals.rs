extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(mut p: Ptr<i32>, mut v: i32) {
    p.write(v);
}
pub fn inc_1(r: LvalueRef<i32>) {
    r.with_mut(|__v| {
        __v.prefix_inc();
    });
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn total_2(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let mut s: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin_const(
            ((v.as_pointer()).clone()).bind_lvalue_const()
        )));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end_const(
            ((v.as_pointer()).clone()).bind_lvalue_const()
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).read());
            s += x;
        }
    }
    return s;
}
pub fn sum_3(mut arr: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(arr, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn countdown_4(mut n: i32, mut step: i32) -> i32 {
    let mut steps: i32 = 0;
    'loop_: while (n > 0) {
        n -= step;
        steps.postfix_inc();
    }
    return steps;
}
pub trait Shape {
    fn scale(&mut self, factor: i32) -> i32;
}
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct Square {
    #[offset(8)]
    pub side: i32,
}
impl Square {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, side).write(2);
    }
}
thread_local!(
    pub static destroyed_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Digit {
    #[offset(0)]
    pub value: i32,
}
impl Digit {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Digit>>) {
        field!(this, value).write(o.with(|__s| __s.value));
    }
}
impl Destructible for Digit {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        destroyed_5.with(|rc| {
            *rc.borrow_mut() =
                ((destroyed_5.with(|rc| *rc.borrow()) * 10) + this.with(|__s| __s.value))
        });
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Position {
    #[offset(0)]
    #[byte_size(8)]
    pub in_: Ptr<CxxVector<Position>>,
    #[offset(8)]
    pub index: i32,
}
impl Position {
    pub fn constructor_1(this: Ptr<Self>, mut v: Ptr<CxxVector<Position>>) {
        field!(this, in_).write((v).clone());
        field!(this, index).write(-1_i32);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Position>>) {
        field!(this, in_).write(o.with(|__s| __s.in_.clone()));
        field!(this, index)
            .write(((CxxVector::size((o.with(|__s| __s.in_.clone())).bind_lvalue_const())) as i32));
    }
}
pub fn local_vectors_6(mut first: bool) {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            (((CxxVector::size((v.as_pointer()).bind_lvalue_const())) as i32) + 1),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read())
                + (CxxVector::back((v.as_pointer()).bind_lvalue()).read())),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const())).wrapping_mul(2_usize)),
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue_const(),
    );
    assert!(
        ((((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 2))
    );
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((CxxVector::element(
                (v.as_pointer()).bind_lvalue(),
                ({
                    CxxVector::push_back_rvalue(
                        (v.as_pointer()).bind_lvalue(),
                        (temporary!(__tmp_0 = Rc::new(RefCell::new(5)))).bind_rvalue(),
                    );
                    4
                } as usize)
            )
            .read())
                == 5)
        )
    };
    assert!(
        (((CxxVector::at(
            (v.as_pointer()).bind_lvalue(),
            ({
                CxxVector::pop_back((v.as_pointer()).bind_lvalue());
                1
            } as usize)
        )
        .read())
            == 2)
            && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize))
    );
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::resize(
            (v.as_pointer()).bind_lvalue(),
            ((match (
                <LvalueRef<Const<RandomAccessIterator<i32>>>>::bind(temporary!(__tmp_2, {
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
                    if Cpp17EqualityComparable::is_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        Constructor::construct(
                            (__tmp_2.as_pointer()),
                            (__last.as_pointer().bind_rvalue(),),
                        );
                    } else {
                        object!(__write, RandomAccessIterator<i32>, |__this| {
                            Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                        });
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                PrefixIncrement::prefix_increment(
                                    __write.as_pointer().bind_lvalue(),
                                );
                                <i32 as AssignableFrom<_>>::assign_from(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                        Constructor::construct(
                            (__tmp_2.as_pointer()),
                            (__write.as_pointer().bind_rvalue(),),
                        );
                    }
                })),
                <LvalueRef<Const<RandomAccessIterator<i32>>>>::bind(temporary!(
                    __tmp_6,
                    (__tmp_6.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                )),
            ) {
                (__tmp_1, __tmp_5) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_1.as_pointer()).clone()).bind_lvalue_const(),
                        ((__tmp_5.as_pointer()).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }) as usize),
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2))
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    object!(range, (CxxVector<i32>), |range| {
        temporary!(__tmp_7: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((range.clone()), ());
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((range.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (range.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_7 = Rc::new(RefCell::new(decay_copy(array.as_pointer().bind_lvalue())))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_8 = Rc::new(RefCell::new(
                        decay_copy(array.as_pointer().bind_lvalue()).offset((3) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    let mut sum: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((range.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((range.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: LvalueRef<i32> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())).clone())
                    .bind_lvalue();
            {
                x.with_mut(|__v| *__v = *__v * 2)
            };
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((range.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((range.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).read());
            sum += x;
        }
    }
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it.clone())
            .write(CxxVector::begin((range.as_pointer()).bind_lvalue())));
        'loop_: while {
            temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer())
                        .write(CxxVector::end((range.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                sum += (Indirection::indirection((it.as_pointer()).bind_lvalue_const()).read());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue());
        }
    }
    assert!((sum == 24));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 3) {
            'for_body: {
                object!(loop_, (CxxVector<i32>), |loop_| Constructor::construct(
                    (loop_.clone()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        decay_copy(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([(*i.borrow()),]))))
                                .as_pointer())
                            .bind_lvalue_const()
                        ),
                        1
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                ));
                if ((*i.borrow()) == 1) {
                    break 'for_body;
                }
                CxxVector::push_back(
                    (loop_.as_pointer()).bind_lvalue(),
                    (i.as_pointer()).bind_lvalue_const(),
                );
                assert!(
                    ({
                        (CxxVector::size((loop_.as_pointer()).bind_lvalue_const()) == 2_usize)
                            && ((CxxVector::element((loop_.as_pointer()).bind_lvalue(), (1_usize))
                                .read())
                                == (*i.borrow()))
                    })
                );
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    object!(erased, (CxxVector<i32>), |erased| Constructor::construct(
        (erased.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (erased.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        ((temporary!(
                            __tmp_11,
                            (__tmp_11.as_pointer())
                                .write(CxxVector::begin((erased.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                (erased.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_12,
                    Constructor::construct(
                        (__tmp_12.as_pointer()),
                        ((temporary!(
                            __tmp_13,
                            (__tmp_13.as_pointer())
                                .write(CxxVector::end((erased.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(
                    ((CxxVector::size((erased.as_pointer()).bind_lvalue_const())) as i32),
                )))
                .as_pointer())
                .bind_rvalue(),
            ));
        }
    };
    assert!(
        (((CxxVector::size((erased.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((erased.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2))
            && ((CxxVector::element((erased.as_pointer()).bind_lvalue(), (2_usize)).read()) == 2))
    );
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(5))).as_pointer()).bind_lvalue_const()
        )
    ));
    (CxxVector::at(
        (if first {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        })
        .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer()
    .with_mut(|__v| __v.postfix_inc());
    CxxVector::push_back_rvalue(
        (if first {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        })
        .bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    assert!(
        ((CxxVector::size((a.as_pointer()).bind_lvalue_const())
            == ((if first { 3 } else { 2 }) as usize))
            && ((CxxVector::element((b.as_pointer()).bind_lvalue(), (0_usize)).read())
                == (if first { 5 } else { 6 })))
    );
    object!(captured, (CxxVector<i32>), |captured| {
        Constructor::construct((captured.clone()), ())
    });
    let add: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: LvalueRef<CxxVector<i32>> =
                <LvalueRef<CxxVector<i32>>>::bind(captured.as_pointer());
        },
        |x: i32| {
            let x: Value<i32> = Rc::new(RefCell::new(x));
            CxxVector::push_back(
                ((captured.as_pointer()).clone()).bind_lvalue(),
                (x.as_pointer()).bind_lvalue_const(),
            );
        }
    )));
    ({ (*add.borrow()).call(3) });
    assert!(((CxxVector::back((captured.as_pointer()).bind_lvalue()).read()) == 3));
}
pub fn destroys_elements_7() {
    object!(boxed, (CxxVector<Digit>), |boxed| Constructor::construct(
        (boxed.clone()),
        ()
    ));
    CxxVector::reserve((boxed.as_pointer()).bind_lvalue(), (3_usize));
    CxxVector::emplace_back(
        (boxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (boxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(2))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (boxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(
                (((CxxVector::size((boxed.as_pointer()).bind_lvalue_const())) as i32) + 3),
            )))
            .as_pointer(),
        ),),
    );
    object!(unboxed, (CxxVector<Digit>), |unboxed| {
        Constructor::construct((unboxed.clone()), ())
    });
    CxxVector::reserve((unboxed.as_pointer()).bind_lvalue(), (1_usize));
    CxxVector::emplace_back(
        (unboxed.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(7))).as_pointer(),
        ),),
    );
}
pub fn copies_while_pushing_8() {
    object!(v, (CxxVector<Position>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (2_usize));
    object!(p, Position::constructor_1((v.as_pointer())));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (p.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (p.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.index)
            == 0)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.index)
                == 1))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut plain: i32 = 1;
    plain += 2;
    plain.postfix_inc();
    assert!((plain == 4));
    let mut typed: i32 = (plain + 1);
    assert!((typed == 5));
    let addr: Value<i32> = Rc::new(RefCell::new(0));
    ({ set_0((addr.as_pointer()), 5) });
    assert!(({ ((*addr.borrow()) == 5) }));
    let ref_: Value<i32> = Rc::new(RefCell::new(1));
    ({ inc_1(<LvalueRef<i32>>::bind(ref_.as_pointer())) });
    let alias: LvalueRef<i32> = <LvalueRef<i32>>::bind(ref_.as_pointer());
    alias.with_mut(|__v| __v.postfix_inc());
    assert!(({ ((*ref_.borrow()) == 3) }));
    let captured: Value<i32> = Rc::new(RefCell::new(7));
    let get: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: LvalueRef<i32> = <LvalueRef<i32>>::bind(captured.as_pointer());
        },
        || -> i32 {
            return (captured.read());
        }
    )));
    (*captured.borrow_mut()) = 8;
    assert!(({ (({ (*get.borrow()).call() }) == 8) }));
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    arr[(0) as usize] = (arr[(3) as usize] * 2);
    arr[(1) as usize].postfix_inc();
    assert!(((arr[(0) as usize] + arr[(1) as usize]) == 11));
    let elem: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    ({ set_0((decay_copy(elem.as_pointer().bind_lvalue()).offset(1)), 6) });
    assert!(({ ((*elem.borrow())[(1) as usize] == 6) }));
    let decayed: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    assert!((({ sum_3(decay_copy(decayed.as_pointer().bind_lvalue()), 3,) }) == 6));
    let elem_ref: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 1])));
    ({
        inc_1(<LvalueRef<i32>>::bind(
            decay_copy(elem_ref.as_pointer().bind_lvalue()).offset(0),
        ))
    });
    assert!(({ ((*elem_ref.borrow())[(0) as usize] == 2) }));
    let mut p: Ptr<i32> = (addr.as_pointer());
    p = (decay_copy(elem.as_pointer().bind_lvalue()).offset(0));
    p.write(9);
    assert!(({ ((*elem.borrow())[(0) as usize] == 9) }));
    let mut str: [i8; 8] = b"abc\0\0\0\0\0".map(i8::from_byte);
    str[(0) as usize] = ('x' as i8);
    assert!(
        (((str[(0) as usize] as i32) == (('x' as i8) as i32))
            && ((str[(3) as usize] as i32) == (('\0' as i8) as i32)))
    );
    let mut zeros: [f64; 16] = [0_f64; 16];
    zeros[(15) as usize] = 1.5_f64;
    assert!(((zeros[(0) as usize] == 0_f64) && (zeros[(15) as usize] == 1.5_f64)));
    assert!((({ countdown_4(10, 1,) }) == 10));
    assert!((({ countdown_4(10, 3,) }) == 4));
    let mut init: i32 = 3;
    let mut pair: Pair = Pair {
        first: init,
        second: (init + 1),
    };
    let mut heap: Ptr<Pair> = Ptr::alloc(Pair {
        first: init,
        second: init,
    });
    assert!(((pair.second == 4) && (heap.with(|__s| __s.first) == 3)));
    heap.delete();
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::construct(
        (vec_.clone()),
        (
            (3_usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        )
    ));
    let four: Value<i32> = Rc::new(RefCell::new(4));
    CxxVector::push_back(
        (vec_.as_pointer()).bind_lvalue(),
        (four.as_pointer()).bind_lvalue_const(),
    );
    let __rhs = ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (3_usize)).read()) + 1);
    (CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
        .as_pointer()
        .write(__rhs);
    (CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    assert!(
        (((CxxVector::size((vec_.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).read()) == 5))
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2))
    );
    let high: Value<i32> = Rc::new(RefCell::new(3));
    let mut low: i32 = {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new(2)));
            (({
                let __a = (high.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (__tmp_14.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __b.clone().bind_lvalue_const(),
                    __a.clone().bind_lvalue_const(),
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
    assert!((low == 2));
    object!(by_ref, (CxxVector<i32>), |by_ref| Constructor::construct(
        (by_ref.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(3))).as_pointer()).bind_lvalue_const()
        )
    ));
    assert!(
        (({
            total_2(<LvalueRef<Const<CxxVector<i32>>>>::bind(
                by_ref.as_pointer(),
            ))
        }) == 6)
    );
    object!(elem_ptr, (CxxVector<i32>), |elem_ptr| {
        Constructor::construct(
            (elem_ptr.clone()),
            (
                (2_usize),
                ((Rc::new(RefCell::new(0))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    ({
        set_0(
            ((CxxVector::element((elem_ptr.as_pointer()).bind_lvalue(), (1_usize))).as_pointer()),
            7,
        )
    });
    assert!(((CxxVector::element((elem_ptr.as_pointer()).bind_lvalue(), (1_usize)).read()) == 7));
    object!(data, (CxxVector<i32>), |data| Constructor::construct(
        (data.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(0))).as_pointer()).bind_lvalue_const()
        )
    ));
    ({ set_0(CxxVector::data((data.as_pointer()).bind_lvalue()), 8) });
    assert!(((CxxVector::element((data.as_pointer()).bind_lvalue(), (0_usize)).read()) == 8));
    ({ local_vectors_6(true) });
    ({ local_vectors_6(false) });
    ({ destroys_elements_7() });
    assert!((destroyed_5.with(|rc| *rc.borrow()) == 7125));
    ({ copies_while_pushing_8() });
    object!(square, Square::constructor_1());
    let mut shape: PtrDyn<dyn Shape> = (square.as_pointer()).to_dyn::<dyn Shape>(|w| w);
    assert!((({ (*shape.upgrade().deref_mut()).scale(3,) }) == 6));
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Digit {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Digit::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl IsNothrowMoveConstructible for Digit {
    type Type = FalseType;
}
impl IsCopyConstructible for Digit {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Position {
    type Type = FalseType;
}
impl IsCopyConstructible for Position {
    type Type = TrueType;
}
impl Constructor<(RvalueRef<Self>,)> for Digit {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Digit::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Digit {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Digit::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for Position {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Position::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Position {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Position::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Shape for Square {
    fn scale(&mut self, mut factor: i32) -> i32 {
        return (factor * { self.side });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_5.with(|_| ());
}

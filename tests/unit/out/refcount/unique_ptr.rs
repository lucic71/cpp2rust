extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct SafePointer {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Option<Value<i32>>,
}
impl SafePointer {
    pub fn inc(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ((field_ptr!(this, ptr))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue())
        .as_pointer()
        .with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<SafePointer>) {
        let _a0 = _a0.as_pointer();
        (field_ptr!(this, ptr)).write(
            (field_ptr!(_a0, ptr))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, ptr)).write(None);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = this.as_pointer();
        {
            field!(this, x).with_mut(|__v| *__v = *__v + k)
        };
        {
            field!(this, y).with_mut(|__v| *__v = *__v + k)
        };
    }
}
pub fn DoStuffWithSafePointer_0(safe_ptr: LvalueRef<Option<Value<SafePointer>>>) {
    let safe_ptr = safe_ptr.as_pointer();
    object!(x1, (Option<Value<i32>>), |x1| (x1.clone())
        .write(Some(new_object::<i32, _, _>(0))));
    object!(x2, (Option<Value<i32>>), |x2| (x2.clone())
        .write(Some(new_object::<i32, _, _>(0))));
    ((x2.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .write(1);
    <Option<Value<i32>> as MoveAssignable>::move_assign(
        (x1.as_pointer()).bind_lvalue(),
        (x2.as_pointer()).bind_rvalue(),
    );
    let mut raw_ptr1: Ptr<i32> = (((x1.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer());
    raw_ptr1.with_mut(|__v| {
        __v.prefix_inc();
    });
    <Option<Value<i32>> as MoveAssignable>::move_assign(
        (field_ptr!(
            ((((safe_ptr).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<SafePointer>>| __p.as_pointer())
                .bind_lvalue())
            .as_pointer()),
            ptr
        ))
        .bind_lvalue(),
        (x1.as_pointer()).bind_rvalue(),
    );
    ({
        SafePointer::inc(LvalueRef::bind(
            ((((safe_ptr).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<SafePointer>>| __p.as_pointer())
                .bind_lvalue())
            .as_pointer()),
        ))
    });
    ({
        SafePointer::inc(LvalueRef::bind(
            ((((safe_ptr).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<SafePointer>>| __p.as_pointer())
                .bind_lvalue())
            .as_pointer()),
        ))
    });
    object!(x3, (Option<Value<i32>>), |x3| (x3.clone())
        .write(Some(new_object::<i32, _, _>(10))));
    object!(x4, (Option<Value<i32>>), |x4| (x4.clone())
        .write(Some(new_object::<i32, _, _>(20))));
    ((x3.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .write(
        (((x3.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            + ((x4.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())),
    );
    <Option<Value<i32>> as MoveAssignable>::move_assign(
        (x4.as_pointer()).bind_lvalue(),
        (x3.as_pointer()).bind_rvalue(),
    );
    let mut raw_ptr2: Ptr<i32> = (((x4.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        .bind_lvalue())
    .as_pointer());
    {
        raw_ptr2.with_mut(|__v| *__v = *__v + 1)
    };
    object!(pair, (Option<Value<Pair>>), |pair| (pair.clone()).write(
        Some(new_object::<Pair, _, _>(Pair {
            x: (raw_ptr2.read()),
            y: 5,
        }))
    ));
    ({
        Pair::inc(
            LvalueRef::bind(
                (((pair.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Pair>>| __p.as_pointer())
                    .bind_lvalue())
                .as_pointer()),
            ),
            10,
        )
    });
    ((field_ptr!(
        ((((safe_ptr).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<SafePointer>>| __p.as_pointer())
            .bind_lvalue())
        .as_pointer()),
        ptr
    ))
    .bind_lvalue_const()
    .as_pointer()
    .with(|__p: &Option<Value<i32>>| __p.as_pointer())
    .bind_lvalue())
    .as_pointer()
    .write(
        ({
            ({
                ((field_ptr!(
                    ((((safe_ptr).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<SafePointer>>| __p.as_pointer())
                        .bind_lvalue())
                    .as_pointer()),
                    ptr
                ))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())
            } + {
                ((pair.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Pair>>| __p.as_pointer())
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| (__s).x)
            })
        } + {
            ((pair.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Pair>>| __p.as_pointer())
                .bind_lvalue())
            .as_pointer()
            .with(|__s| (__s).y)
        }),
    );
}
pub fn Consume_1(safe_ptr: ParameterObject<Option<Value<SafePointer>>>) -> i32 {
    let safe_ptr = safe_ptr.as_pointer();
    object!(x, (Option<Value<SafePointer>>), |x| (x.clone()).write(
        ((safe_ptr).clone())
            .bind_rvalue()
            .as_pointer()
            .with_mut(Option::take)
    ));
    object!(p, (Option<Value<Pair>>), |p| (p.clone())
        .write((Ptr::alloc(<Pair>::default())).to_owned_opt()));
    return (((field_ptr!(
        (((x.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<SafePointer>>| __p.as_pointer())
            .bind_lvalue())
        .as_pointer()),
        ptr
    ))
    .bind_lvalue_const()
    .as_pointer()
    .with(|__p: &Option<Value<i32>>| __p.as_pointer())
    .bind_lvalue()
    .read())
        + (p.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Pair>>| __p.as_pointer())
            .with(|__s| __s.x));
}
pub fn RndStuff_2() {
    object!(x1, (Option<Value<Box<[i32]>>>), |x1| (x1.clone())
        .write(None));
    object!(x2, (Option<Value<Box<[i32]>>>), |x2| (x2.clone()).write(
        (Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt()
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                ((x2.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .write(1);
            }
            i.prefix_inc();
        }
    }
    (x2.as_pointer()).bind_lvalue().as_pointer().write(
        (Ptr::alloc_array((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                ((x2.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .write(2);
            }
            i.prefix_inc();
        }
    }
    let mut p2: Ptr<i32> = (x2.as_pointer()).bind_lvalue_const().as_pointer().with(
        |__p: &Option<Value<Box<[i32]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        },
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                assert!(((elem!(p2, i).read()) == 2));
            }
            i.prefix_inc();
        }
    }
    object!(x3, (Option<Value<Box<[Pair]>>>), |x3| (x3.clone()).write(
        Some(Rc::new(RefCell::new(
            (0..(10_usize))
                .map(|_| <Pair>::default())
                .collect::<Box<[_]>>(),
        )))
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                ((x3.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Pair]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .write(Pair { x: 1, y: 2 });
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: Ptr<Pair> = (x3.as_pointer()).bind_lvalue_const().as_pointer().with(
        |__p: &Option<Value<Box<[Pair]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        },
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                assert!((elem!(p3_0, i).with(|__s| __s.x) == 1));
                assert!((elem!(p3_0, i).with(|__s| __s.y) == 2));
                ({
                    Pair::inc(
                        LvalueRef::bind(
                            ((x3.as_pointer())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[Pair]>>>| match __p {
                                    None => Ptr::null(),
                                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                                })
                                .offset((i as usize))
                                .bind_lvalue())
                            .as_pointer(),
                        ),
                        10,
                    )
                });
                assert!((elem!(p3_0, i).with(|__s| __s.x) == 11));
                assert!((elem!(p3_0, i).with(|__s| __s.y) == 12));
            }
            i.prefix_inc();
        }
    }
    (x3.as_pointer()).bind_lvalue().as_pointer().write(
        (Ptr::alloc_array(
            (0..50_usize)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        ))
        .to_owned_opt(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                ((x3.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Pair]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .write(Pair {
                    x: -1_i32,
                    y: -2_i32,
                });
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: Ptr<Pair> = (x3.as_pointer()).bind_lvalue_const().as_pointer().with(
        |__p: &Option<Value<Box<[Pair]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        },
    );
    assert!(({ (p3_0).clone() } != { (p3_1).clone() }));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                assert!((elem!(p3_1, i).with(|__s| __s.x) == -1_i32));
                assert!((elem!(p3_1, i).with(|__s| __s.y) == -2_i32));
                ({
                    Pair::inc(
                        LvalueRef::bind(
                            ((x3.as_pointer())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[Pair]>>>| match __p {
                                    None => Ptr::null(),
                                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                                })
                                .offset((i as usize))
                                .bind_lvalue())
                            .as_pointer(),
                        ),
                        -10_i32,
                    )
                });
                assert!((elem!(p3_1, i).with(|__s| __s.x) == -11_i32));
                assert!((elem!(p3_1, i).with(|__s| __s.y) == -12_i32));
            }
            i.prefix_inc();
        }
    }
}
pub fn unique_ptr_that_wraps_container_3() {
    object!(v, (Option<Value<Box<[Vec<i8>]>>>), |v| (v.clone()).write(
        Some(Rc::new(RefCell::new(
            (0..(2_usize)).map(|_| vec![0]).collect::<Box<[_]>>(),
        )))
    ));
    assert!(
        ((((v.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Vec<i8>]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((0_usize))
            .bind_lvalue())
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| __v.len() - 1)
            == 0_usize)
    );
    assert!(
        ((((v.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Vec<i8>]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((1_usize))
            .bind_lvalue())
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| __v.len() - 1)
            == 0_usize)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    pub y: i64,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, x).write(a);
        field!(this, y).write((b as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct SelfPointer {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SelfPointer>,
}
impl SelfPointer {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, self_).write((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Incremented {
    #[offset(0)]
    pub n: i32,
}
impl Incremented {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, n).write(a);
        field!(this, n).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveCounter {
    #[offset(0)]
    pub moves: i32,
}
impl MoveCounter {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, moves).write(a);
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<MoveCounter>) {
        let o = o.as_pointer();
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct DestroyCounter {
    #[offset(0)]
    #[byte_size(8)]
    pub target: Ptr<i32>,
}
impl DestroyCounter {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, target).write((p).clone());
    }
}
impl Destructible for DestroyCounter {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.target.clone()).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Text {
    #[offset(0)]
    pub constant: bool,
}
impl Text {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, constant).write(false);
        field!(this, constant).write((s).is_null());
    }
    pub fn constructor_2(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, constant).write(false);
        field!(this, constant).write(!((s).is_null()));
    }
}
pub fn make_unique_constructors_4() {
    let k: Value<i32> = Rc::new(RefCell::new(5));
    object!(simple, (Option<Value<Point>>), |simple| (simple.clone())
        .write(Some(new_object::<Point, _, _>({
            let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Point::constructor_1(__v.as_pointer(), 3, 4);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))));
    object!(lvalues, (Option<Value<Point>>), |lvalues| (lvalues.clone())
        .write(Some(new_object::<Point, _, _>({
            let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Point::constructor_1(__v.as_pointer(), { (*k.borrow()) }, { (*k.borrow()) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }))));
    object!(copy, (Option<Value<Point>>), |copy| (copy.clone()).write(
        Some(new_object::<Point, _, _>({
            (*((simple.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Point>>| __p.as_pointer())
                .bind_lvalue())
            .as_pointer()
            .upgrade()
            .deref())
        }))
    ));
    assert!(
        (((simple.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Point>>| __p.as_pointer())
            .with(|__s| __s.x)
            == 3)
            && ((simple.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Point>>| __p.as_pointer())
                .with(|__s| __s.y)
                == 4_i64))
    );
    assert!(
        (((lvalues.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Point>>| __p.as_pointer())
            .with(|__s| __s.x)
            == 5)
            && ((lvalues.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Point>>| __p.as_pointer())
                .with(|__s| __s.y)
                == 5_i64))
    );
    assert!(
        (((copy.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Point>>| __p.as_pointer())
            .with(|__s| __s.x)
            == 3)
            && ((copy.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Point>>| __p.as_pointer())
                .with(|__s| __s.y)
                == 4_i64))
    );
    object!(reads_last, (Option<Value<Point>>), |reads_last| {
        (reads_last.clone()).write(Some(new_object::<Point, _, _>((
            <LvalueRef<i32>>::bind(k.as_pointer()),
            <RvalueRef<i32>>::bind(
                ({ Rc::new(RefCell::new((*k.borrow_mut()).postfix_inc())) }).as_pointer(),
            ),
        ))))
    });
    assert!(
        (((reads_last.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Point>>| __p.as_pointer())
            .with(|__s| __s.x)
            == 6)
            && ((reads_last.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Point>>| __p.as_pointer())
                .with(|__s| __s.y)
                == 5_i64))
    );
    object!(self_, (Option<Value<SelfPointer>>), |self_| (self_.clone())
        .write(Some(new_object::<SelfPointer, _, _>((
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        )))));
    assert!(
        ({
            (self_.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<SelfPointer>>| __p.as_pointer())
                .with(|__s| __s.self_.clone())
        } == {
            (self_.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<SelfPointer>>| __p.as_pointer())
        })
    );
    object!(body, (Option<Value<Incremented>>), |body| (body.clone())
        .write(Some(new_object::<Incremented, _, _>((
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        )))));
    assert!(
        ((body.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Incremented>>| __p.as_pointer())
            .with(|__s| __s.n)
            == 2)
    );
    object!(in_place, (Option<Value<MoveCounter>>), |in_place| {
        (in_place.clone()).write(Some(new_object::<MoveCounter, _, _>((
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(0))).as_pointer()),
        ))))
    });
    object!(moved, (Option<Value<MoveCounter>>), |moved| {
        temporary!(__tmp_0: Value<MoveCounter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (moved.clone()).write(Some(new_object::<MoveCounter, _, _>((<RvalueRef<
            MoveCounter,
        >>::bind(
            temporary!(
            __tmp_0,
            MoveCounter::constructor_1(__tmp_0.as_pointer(), 0)
        )
        ),))))
    });
    assert!(
        (((in_place.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<MoveCounter>>| __p.as_pointer())
            .with(|__s| __s.moves)
            == 0)
            && ((moved.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<MoveCounter>>| __p.as_pointer())
                .with(|__s| __s.moves)
                == 1))
    );
    let buffer: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"a\0")));
    let text: Value<Ptr<i8>> = Rc::new(RefCell::new(decay_copy(buffer.as_pointer().bind_lvalue())));
    let constant_text: Value<Ptr<i8>> =
        Rc::new(RefCell::new(decay_copy(buffer.as_pointer().bind_lvalue())));
    {
        temporary!(__tmp_1: Value<Option<Value<Text>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!((temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(Some(new_object::<Text, _, _>((
                    <LvalueRef<Ptr<i8>>>::bind(text.as_pointer()),
                ))))
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Text>>| __p.as_pointer())
            .with(|__s| __s.constant)))
        )
    };
    {
        temporary!(__tmp_2: Value<Option<Value<Text>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(Some(new_object::<Text, _, _>((
                    <LvalueRef<Ptr<i8>>>::bind(constant_text.as_pointer()),
                    OverloadMarker::<1>,
                ))))
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Text>>| __p.as_pointer())
            .with(|__s| __s.constant))
        )
    };
    let size: Value<usize> = Rc::new(RefCell::new(6_usize));
    object!(from_size, (Option<Value<Point>>), |from_size| (from_size
        .clone())
    .write(Some(new_object::<Point, _, _>({
        let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Point::constructor_1(__v.as_pointer(), { ((*size.borrow()) as i32) }, {
            ((*size.borrow()) as i32)
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }))));
    object!(moves, (Option<Value<MoveCounter>>), |moves| (moves.clone())
        .write(Some(new_object::<MoveCounter, _, _>((
            <LvalueRef<u64>>::bind((size.as_pointer()).reinterpret_cast::<u64>()),
        )))));
    object!(scalar, (Option<Value<u64>>), |scalar| (scalar.clone())
        .write(Some(new_object::<u64, _, _>({
            ((*size.borrow()) as u64)
        }))));
    object!(array, (Option<Value<Box<[i32]>>>), |array| (array.clone())
        .write(Some(Rc::new(RefCell::new(
            (0..({ (*size.borrow()) }))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        )))));
    assert!(
        ((((from_size.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Point>>| __p.as_pointer())
            .with(|__s| __s.y)
            == 6_i64)
            && ((moves.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<MoveCounter>>| __p.as_pointer())
                .with(|__s| __s.moves)
                == 6))
            && (((scalar.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<u64>>| __p.as_pointer())
                .bind_lvalue()
                .read())
                == 6_u64))
    );
    assert!(
        (((array.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset(({ (*size.borrow()).wrapping_sub(1_usize) }))
            .bind_lvalue()
            .read())
            == 0)
    );
    let destroyed: Value<i32> = Rc::new(RefCell::new(0));
    object!(counter, (Option<Value<DestroyCounter>>), |counter| {
        (counter.clone()).write(Some(new_object::<DestroyCounter, _, _>((<RvalueRef<
            Ptr<i32>,
        >>::bind(
            (Rc::new(RefCell::new((destroyed.as_pointer())))).as_pointer(),
        ),))))
    });
    assert!(
        ({
            ((*destroyed.borrow()) == 0)
                && ({
                    (counter.as_pointer())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<DestroyCounter>>| __p.as_pointer())
                        .with(|__s| __s.target.clone())
                } == { (destroyed.as_pointer()) })
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(x, (Option<Value<i32>>), |x| (x.clone())
        .write(Some(new_object::<i32, _, _>(0))));
    object!(safe_ptr, (Option<Value<SafePointer>>), |safe_ptr| {
        temporary!(__tmp_3: Value<SafePointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (safe_ptr.clone()).write(Some(new_object::<SafePointer, _, _>((<RvalueRef<
            SafePointer,
        >>::bind(
            temporary!(
            __tmp_3,
            {
                (field_ptr!(__tmp_3.as_pointer(), ptr)).write(
                    (x.as_pointer())
                        .bind_rvalue()
                        .as_pointer()
                        .with_mut(Option::take),
                );
            }
        )
        ),))))
    });
    ({ DoStuffWithSafePointer_0(LvalueRef::bind(safe_ptr.as_pointer())) });
    {
        temporary!(__tmp_4: Value<Option<Value<SafePointer>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_4,
                    (__tmp_4.as_pointer()).write(
                        (safe_ptr.as_pointer())
                            .bind_rvalue()
                            .as_pointer()
                            .with_mut(Option::take)
                    )
                );
                Consume_1(ParameterObject::bind(__tmp_4.as_pointer()))
            }) == 60)
        )
    };
    object!(p, (Option<Value<i32>>), |p| (p.clone())
        .write((Ptr::alloc(1)).to_owned_opt()));
    (p.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .write((Ptr::alloc(2)).to_owned_opt());
    assert!(
        (((p.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 2)
    );
    (p.as_pointer()).bind_lvalue().as_pointer().write(None);
    assert!(
        ((p.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.is_none()))
    );
    ({ unique_ptr_that_wraps_container_3() });
    ({ make_unique_constructors_4() });
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for Point {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<i32>, RvalueRef<i32>)) {
        let (args_1, args_2) = __args;
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Point::constructor_1(__p.clone(), (args_1.read()), (args_2.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for SelfPointer {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            SelfPointer::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for Incremented {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Incremented::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for MoveCounter {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MoveCounter::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for MoveCounter {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MoveCounter::constructor_2(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<Ptr<i8>>,), OrphanRuleMarker> for Text {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<Ptr<i8>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Text::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<Ptr<i8>>, OverloadMarker<1>), OrphanRuleMarker> for Text {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<Ptr<i8>>, OverloadMarker<1>)) {
        let (args, _) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Text::constructor_2(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<u64>,), OrphanRuleMarker> for MoveCounter {
    fn construct_from(p: Ptr<Self>, __args: (LvalueRef<u64>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MoveCounter::constructor_1(__p.clone(), ((args.read()) as i32));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Ptr<i32>>,), OrphanRuleMarker> for DestroyCounter {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Ptr<i32>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            DestroyCounter::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for SafePointer {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            SafePointer::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Constructor<()> for Pair {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}

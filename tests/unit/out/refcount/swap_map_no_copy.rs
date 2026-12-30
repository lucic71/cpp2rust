extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Tracked>>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<Tracked>>::bind((this).clone());
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return <LvalueRef<Tracked>>::bind((this).clone());
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Tracked,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Tracked,
}
impl Pair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Pair>>) {
        Tracked::constructor_3(
            field_ptr!(this, x),
            <LvalueRef<Const<Tracked>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        Tracked::constructor_3(
            field_ptr!(this, y),
            <LvalueRef<Const<Tracked>>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pair>) {
        Tracked::constructor_4(
            field_ptr!(this, x),
            <RvalueRef<Tracked>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        Tracked::constructor_4(
            field_ptr!(this, y),
            <RvalueRef<Tracked>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Pair {
    fn default() -> Self {
        {
            Pair {
                x: <Tracked>::default(),
                y: <Tracked>::default(),
            }
        }
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Arrays {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[Tracked]>,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub b: Box<[Tracked]>,
}
impl Arrays {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Arrays>>) {
        for __tmp_0 in 0..2 {
            Tracked::constructor_3(
                decay_copy(field_ptr!(this, a).bind_lvalue()).offset(__tmp_0),
                <LvalueRef<Const<Tracked>>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), a).bind_lvalue_const()).offset(__tmp_0),
                ),
            );
        }
        for __tmp_1 in 0..2 {
            Tracked::constructor_3(
                decay_copy(field_ptr!(this, b).bind_lvalue()).offset(__tmp_1),
                <LvalueRef<Const<Tracked>>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), b).bind_lvalue_const()).offset(__tmp_1),
                ),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Arrays>) {
        for __tmp_2 in 0..2 {
            Tracked::constructor_4(
                decay_copy(field_ptr!(this, a).bind_lvalue()).offset(__tmp_2),
                <RvalueRef<Tracked>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), a).bind_lvalue()).offset(__tmp_2),
                ),
            );
        }
        for __tmp_3 in 0..2 {
            Tracked::constructor_4(
                decay_copy(field_ptr!(this, b).bind_lvalue()).offset(__tmp_3),
                <RvalueRef<Tracked>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), b).bind_lvalue()).offset(__tmp_3),
                ),
            );
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arrays {
    fn default() -> Self {
        {
            Arrays {
                a: (0..2)
                    .map(|_| <Tracked>::default())
                    .collect::<Box<[Tracked]>>(),
                b: (0..2)
                    .map(|_| <Tracked>::default())
                    .collect::<Box<[Tracked]>>(),
            }
        }
    }
}
thread_local!(
    pub static copy_only_copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copy_only_dtors_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, MoveAssignable)]
#[byte_size(4)]
pub struct CopyOnly {
    #[offset(0)]
    pub v: i32,
}
impl CopyOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<CopyOnly>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for CopyOnly {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*copy_only_dtors_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for CopyOnly {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<CopyOnly>>) -> LvalueRef<CopyOnly> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copy_only_copies_1.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<CopyOnly>>::bind((this).clone());
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct CopyOnlyPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: CopyOnly,
    #[offset(4)]
    #[byte_size(4)]
    pub y: CopyOnly,
}
impl CopyOnlyPair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<CopyOnlyPair>>) {
        CopyOnly::constructor_2(
            field_ptr!(this, x),
            <LvalueRef<Const<CopyOnly>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        CopyOnly::constructor_2(
            field_ptr!(this, y),
            <LvalueRef<Const<CopyOnly>>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<CopyOnlyPair>) {
        CopyOnly::constructor_2(
            field_ptr!(this, x),
            <LvalueRef<Const<CopyOnly>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        CopyOnly::constructor_2(
            field_ptr!(this, y),
            <LvalueRef<Const<CopyOnly>>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
}
thread_local!(
    pub static moves_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static move_assigns_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moved_dtors_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Moved {
    #[offset(0)]
    pub v: i32,
}
impl Moved {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Moved>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Moved>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Moved {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Moved>>) -> LvalueRef<Moved> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<Moved>>::bind((this).clone());
    }
}
impl MoveAssignable for Moved {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Moved>) -> LvalueRef<Moved> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<Moved>>::bind((this).clone());
    }
}
impl Destructible for Moved {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*moved_dtors_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct MovedPair {
    #[offset(0)]
    #[byte_size(4)]
    pub x: Moved,
    #[offset(4)]
    #[byte_size(4)]
    pub y: Moved,
}
impl MovedPair {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<MovedPair>>) {
        Moved::constructor_2(
            field_ptr!(this, x),
            <LvalueRef<Const<Moved>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        Moved::constructor_2(
            field_ptr!(this, y),
            <LvalueRef<Const<Moved>>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MovedPair>) {
        Moved::constructor_3(
            field_ptr!(this, x),
            <RvalueRef<Moved>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        Moved::constructor_3(
            field_ptr!(this, y),
            <RvalueRef<Moved>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
}
pub fn swapped_once_6() -> bool {
    let mut ok: bool = ((moves_3.with(|rc| *rc.borrow()) == 1)
        && (move_assigns_4.with(|rc| *rc.borrow()) == 2))
        && (moved_dtors_5.with(|rc| *rc.borrow()) == 1);
    moves_3.with(|rc| {
        *rc.borrow_mut() = {
            move_assigns_4.with(|rc| {
                *rc.borrow_mut() = {
                    moved_dtors_5.with(|rc| *rc.borrow_mut() = 0);
                    moved_dtors_5.with(|rc| *rc.borrow())
                }
            });
            move_assigns_4.with(|rc| *rc.borrow())
        }
    });
    return ok;
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        (field_ptr!(this, p)).write(
            (field_ptr!(_a0.as_pointer(), p))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, p)).write(None);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Tracked::constructor_2(1));
    object!(b, Tracked::constructor_2(2));
    swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*a.borrow()).v } == 2) && ({ (*b.borrow()).v } == 1)));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(m1, (Map<i32, CxxPair<i32, Tracked>>), |m1| (m1.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_4: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4, Tracked::constructor_2(__tmp_4.as_pointer(), 10));
            <Tracked as MoveAssignable>::move_assign(
                LvalueRef::bind(
                    ({
                        temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
                        ({
                            let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_5.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| {
                                __m.subscript_move(__key, || <Tracked>::default_constructed())
                            })
                        })
                        .as_pointer()
                    }),
                ),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_6: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_6, Tracked::constructor_2(__tmp_6.as_pointer(), 20));
            <Tracked as MoveAssignable>::move_assign(
                LvalueRef::bind(
                    ({
                        temporary!(__tmp_7 = Rc::new(RefCell::new(2)));
                        ({
                            let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_7.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| {
                                __m.subscript_move(__key, || <Tracked>::default_constructed())
                            })
                        })
                        .as_pointer()
                    }),
                ),
                RvalueRef::bind(__tmp_6.as_pointer()),
            )
        })
    };
    object!(m2, (Map<i32, CxxPair<i32, Tracked>>), |m2| (m2.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_8: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_8, Tracked::constructor_2(__tmp_8.as_pointer(), 30));
            <Tracked as MoveAssignable>::move_assign(
                LvalueRef::bind(
                    ({
                        temporary!(__tmp_9 = Rc::new(RefCell::new(3)));
                        ({
                            let __map = (m2.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_9.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| {
                                __m.subscript_move(__key, || <Tracked>::default_constructed())
                            })
                        })
                        .as_pointer()
                    }),
                ),
                RvalueRef::bind(__tmp_8.as_pointer()),
            )
        })
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        swap(
            ({
                temporary!(__tmp_10 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_10.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Tracked>::default_constructed())
                    })
                })
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                temporary!(__tmp_11 = Rc::new(RefCell::new(2)));
                ({
                    let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_11.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Tracked>::default_constructed())
                    })
                })
                .as_pointer()
            })
            .bind_lvalue(),
        )
    };
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_12 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_12.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Tracked>::default_constructed())
                    })
                })
                .as_pointer()
                .with(|__s| __s.v)
            } == 20)
                && ({
                    temporary!(__tmp_13 = Rc::new(RefCell::new(2)));
                    ({
                        let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_13.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| {
                            __m.subscript_move(__key, || <Tracked>::default_constructed())
                        })
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                } == 10))
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    swap(
        (m1.as_pointer()).bind_lvalue(),
        (m2.as_pointer()).bind_lvalue(),
    );
    {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((m1.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 1_usize)
                && ({
                    temporary!(__tmp_14 = Rc::new(RefCell::new(3)));
                    ({
                        let __map = (m1.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_14.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| {
                            __m.subscript_move(__key, || <Tracked>::default_constructed())
                        })
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                } == 30))
        )
    };
    {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((m2.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 2_usize)
                && ({
                    temporary!(__tmp_15 = Rc::new(RefCell::new(1)));
                    ({
                        let __map = (m2.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_15.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| {
                            __m.subscript_move(__key, || <Tracked>::default_constructed())
                        })
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                } == 20))
                && ({
                    temporary!(__tmp_16 = Rc::new(RefCell::new(2)));
                    ({
                        let __map = (m2.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_16.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| {
                            __m.subscript_move(__key, || <Tracked>::default_constructed())
                        })
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                } == 10))
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(decay_copy(arr.as_pointer().bind_lvalue()).offset(0), 1);
        Tracked::constructor_2(decay_copy(arr.as_pointer().bind_lvalue()).offset(1), 2);
        Tracked::constructor_2(decay_copy(arr.as_pointer().bind_lvalue()).offset(2), 3);
    };
    swap(
        (decay_copy(arr.as_pointer().bind_lvalue()).offset(0)).bind_lvalue(),
        (decay_copy(arr.as_pointer().bind_lvalue()).offset(2)).bind_lvalue(),
    );
    assert!(
        (({ (*arr.borrow())[(0) as usize].v } == 3) && ({ (*arr.borrow())[(2) as usize].v } == 1))
    );
    swap(
        (decay_copy(arr.as_pointer().bind_lvalue()).offset(1)).bind_lvalue(),
        (decay_copy(arr.as_pointer().bind_lvalue()).offset(1)).bind_lvalue(),
    );
    assert!(({ (*arr.borrow())[(1) as usize].v } == 2));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(vec_, (CxxVector<Tracked>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    CxxVector::emplace_back(
        (vec_.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(4))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (vec_.as_pointer()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(5))).as_pointer(),
        ),),
    );
    swap(
        ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
    );
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 5)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 4))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let pairs: Value<Box<[Pair]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            Tracked::constructor_2(
                field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(0), x),
                6,
            );
            Tracked::constructor_2(
                field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(0), y),
                7,
            );
        };
        {
            Tracked::constructor_2(
                field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(1), x),
                8,
            );
            Tracked::constructor_2(
                field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(1), y),
                9,
            );
        };
    };
    object!(p, (Pair), |p| {
        Tracked::constructor_2(field_ptr!(p.clone(), x), 10);
        Tracked::constructor_2(field_ptr!(p.clone(), y), 11);
    });
    swap(
        (field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(0), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*pairs.borrow())[(0) as usize].x.v } == 11) && ({ (*p.borrow()).y.v } == 6)));
    swap(
        (decay_copy(pairs.as_pointer().bind_lvalue()).offset(0)).bind_lvalue(),
        (decay_copy(pairs.as_pointer().bind_lvalue()).offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*pairs.borrow())[(0) as usize].x.v } == 8)
            && ({ (*pairs.borrow())[(1) as usize].x.v } == 11))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    swap(
        (field_ptr!(p.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(p.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*p.borrow()).x.v } == 6) && ({ (*p.borrow()).y.v } == 10)));
    swap(
        (field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(0), x)).bind_lvalue(),
        (field_ptr!(decay_copy(pairs.as_pointer().bind_lvalue()).offset(1), y)).bind_lvalue(),
    );
    assert!(
        (({ (*pairs.borrow())[(0) as usize].x.v } == 7)
            && ({ (*pairs.borrow())[(1) as usize].y.v } == 8))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let arrays: Value<Arrays> = Rc::new(RefCell::new(<Arrays>::default()));
    field!(array_elem!(arrays.as_pointer(), a, 0), v).write(1);
    field!(array_elem!(arrays.as_pointer(), b, 1), v).write(2);
    swap(
        (decay_copy(field_ptr!(arrays.as_pointer(), a).bind_lvalue()).offset((0) as isize))
            .bind_lvalue(),
        (decay_copy(field_ptr!(arrays.as_pointer(), b).bind_lvalue()).offset((1) as isize))
            .bind_lvalue(),
    );
    assert!(
        ((array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 2)
            && (array_elem!(arrays.as_pointer(), b, 1).with(|__s| __s.v) == 1))
    );
    swap(
        (decay_copy(field_ptr!(arrays.as_pointer(), a).bind_lvalue()).offset((0) as isize))
            .bind_lvalue(),
        (decay_copy(field_ptr!(arrays.as_pointer(), a).bind_lvalue()).offset((1) as isize))
            .bind_lvalue(),
    );
    assert!(
        ((array_elem!(arrays.as_pointer(), a, 0).with(|__s| __s.v) == 0)
            && (array_elem!(arrays.as_pointer(), a, 1).with(|__s| __s.v) == 2))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(grid, (CxxVector<CxxVector<Tracked>>), |grid| {
        Constructor::construct((grid.clone()), ((2_usize),))
    });
    CxxVector::emplace_back(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(2))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(3))).as_pointer(),
        ),),
    );
    swap(
        ((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (1_usize),
        ))
        .as_pointer())
        .bind_lvalue(),
        ((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue(),
            (0_usize),
        ))
        .as_pointer())
        .bind_lvalue(),
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue(),
            (1_usize)
        ))
        .as_pointer()
        .with(|__s| __s.v)
            == 3)
            && ((CxxVector::element(
                ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_pointer()
            .with(|__s| __s.v)
                == 2))
    );
    swap(
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
    );
    assert!(
        ((CxxVector::size(
            ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue_const()
        ) == 1_usize)
            && ((CxxVector::element(
                ((CxxVector::element((grid.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_pointer()
            .with(|__s| __s.v)
                == 2))
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    let maps: Value<Box<[Map<i32, CxxPair<i32, Tracked>>]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_17 in 0..2 {
        (decay_copy(maps.as_pointer().bind_lvalue()).offset(__tmp_17)).write(Map::new());
    }
    let _dtor_maps = DestroyGuard::new(&maps);
    {
        temporary!(__tmp_18: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_18, Tracked::constructor_2(__tmp_18.as_pointer(), 1));
            <Tracked as MoveAssignable>::move_assign(
                LvalueRef::bind(
                    ({
                        temporary!(__tmp_19 = Rc::new(RefCell::new(1)));
                        ({
                            let __map = (decay_copy(maps.as_pointer().bind_lvalue()).offset(0))
                                .bind_lvalue()
                                .as_pointer();
                            let __key = (__tmp_19.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| {
                                __m.subscript_move(__key, || <Tracked>::default_constructed())
                            })
                        })
                        .as_pointer()
                    }),
                ),
                RvalueRef::bind(__tmp_18.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_20: Value<Tracked > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20, Tracked::constructor_2(__tmp_20.as_pointer(), 2));
            <Tracked as MoveAssignable>::move_assign(
                LvalueRef::bind(
                    ({
                        temporary!(__tmp_21 = Rc::new(RefCell::new(2)));
                        ({
                            let __map = (decay_copy(maps.as_pointer().bind_lvalue()).offset(1))
                                .bind_lvalue()
                                .as_pointer();
                            let __key = (__tmp_21.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| {
                                __m.subscript_move(__key, || <Tracked>::default_constructed())
                            })
                        })
                        .as_pointer()
                    }),
                ),
                RvalueRef::bind(__tmp_20.as_pointer()),
            )
        })
    };
    swap(
        (decay_copy(maps.as_pointer().bind_lvalue()).offset(0)).bind_lvalue(),
        (decay_copy(maps.as_pointer().bind_lvalue()).offset(1)).bind_lvalue(),
    );
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((decay_copy(maps.as_pointer().bind_lvalue()).offset(0))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 1_usize)
                && ({
                    temporary!(__tmp_22 = Rc::new(RefCell::new(2)));
                    ({
                        let __map = (decay_copy(maps.as_pointer().bind_lvalue()).offset(0))
                            .bind_lvalue()
                            .as_pointer();
                        let __key = (__tmp_22.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| {
                            __m.subscript_move(__key, || <Tracked>::default_constructed())
                        })
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                } == 2))
        )
    };
    {
        temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((decay_copy(maps.as_pointer().bind_lvalue()).offset(1))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 1_usize)
                && ({
                    temporary!(__tmp_23 = Rc::new(RefCell::new(1)));
                    ({
                        let __map = (decay_copy(maps.as_pointer().bind_lvalue()).offset(1))
                            .bind_lvalue()
                            .as_pointer();
                        let __key = (__tmp_23.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| {
                            __m.subscript_move(__key, || <Tracked>::default_constructed())
                        })
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                } == 1))
        )
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(c1, CopyOnly::constructor_1(1));
    object!(c2, CopyOnly::constructor_1(2));
    swap(
        (c1.as_pointer()).bind_lvalue(),
        (c2.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*c1.borrow()).v } == 2) && ({ (*c2.borrow()).v } == 1)));
    assert!(
        ((copy_only_copies_1.with(|rc| *rc.borrow()) == 3)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 1))
    );
    object!(cp, (CopyOnlyPair), |cp| {
        CopyOnly::constructor_1(field_ptr!(cp.clone(), x), 3);
        CopyOnly::constructor_1(field_ptr!(cp.clone(), y), 4);
    });
    swap(
        (field_ptr!(cp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(cp.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*cp.borrow()).x.v } == 4) && ({ (*cp.borrow()).y.v } == 3)));
    assert!(
        ((copy_only_copies_1.with(|rc| *rc.borrow()) == 6)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 2))
    );
    let carr: Value<Box<[CopyOnly]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        CopyOnly::constructor_1(decay_copy(carr.as_pointer().bind_lvalue()).offset(0), 5);
        CopyOnly::constructor_1(decay_copy(carr.as_pointer().bind_lvalue()).offset(1), 6);
    };
    let _dtor_carr = DestroyGuard::new(&carr);
    swap(
        (decay_copy(carr.as_pointer().bind_lvalue()).offset(0)).bind_lvalue(),
        (decay_copy(carr.as_pointer().bind_lvalue()).offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*carr.borrow())[(0) as usize].v } == 6)
            && ({ (*carr.borrow())[(1) as usize].v } == 5))
    );
    assert!(
        ((copy_only_copies_1.with(|rc| *rc.borrow()) == 9)
            && (copy_only_dtors_2.with(|rc| *rc.borrow()) == 3))
    );
    object!(mv1, Moved::constructor_1(1));
    object!(mv2, Moved::constructor_1(2));
    swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv2.as_pointer()).bind_lvalue(),
    );
    assert!((({ (*mv1.borrow()).v } == 2) && ({ (*mv2.borrow()).v } == 1)));
    assert!(({ swapped_once_6() }));
    object!(mp, (MovedPair), |mp| {
        Moved::constructor_1(field_ptr!(mp.clone(), x), 3);
        Moved::constructor_1(field_ptr!(mp.clone(), y), 4);
    });
    swap(
        (field_ptr!(mp.as_pointer(), x)).bind_lvalue(),
        (field_ptr!(mp.as_pointer(), y)).bind_lvalue(),
    );
    assert!((({ (*mp.borrow()).x.v } == 4) && ({ (*mp.borrow()).y.v } == 3)));
    assert!(({ swapped_once_6() }));
    let marr: Value<Box<[Moved]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Moved::constructor_1(decay_copy(marr.as_pointer().bind_lvalue()).offset(0), 5);
        Moved::constructor_1(decay_copy(marr.as_pointer().bind_lvalue()).offset(1), 6);
    };
    let _dtor_marr = DestroyGuard::new(&marr);
    swap(
        (decay_copy(marr.as_pointer().bind_lvalue()).offset(0)).bind_lvalue(),
        (decay_copy(marr.as_pointer().bind_lvalue()).offset(1)).bind_lvalue(),
    );
    assert!(
        (({ (*marr.borrow())[(0) as usize].v } == 6)
            && ({ (*marr.borrow())[(1) as usize].v } == 5))
    );
    assert!(({ swapped_once_6() }));
    swap(
        (mv1.as_pointer()).bind_lvalue(),
        (mv1.as_pointer()).bind_lvalue(),
    );
    assert!(({ (*mv1.borrow()).v } == 2));
    assert!(({ swapped_once_6() }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 0));
    object!(o1, (Owner), |o1| {
        (field_ptr!(o1.clone(), p)).write(Some(new_object::<i32, _, _>(1)));
    });
    object!(o2, (Owner), |o2| {
        (field_ptr!(o2.clone(), p)).write(Some(new_object::<i32, _, _>(2)));
    });
    swap(
        (o1.as_pointer()).bind_lvalue(),
        (o2.as_pointer()).bind_lvalue(),
    );
    assert!(
        ((((field_ptr!(o1.as_pointer(), p))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 2)
            && (((field_ptr!(o2.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())
                == 1))
    );
    return copies_0.with(|rc| *rc.borrow());
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Tracked
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Tracked::constructor_2(__p.clone(), (args.read()));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Tracked::constructor_4(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<()> for Tracked {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl IsNothrowMoveConstructible for Tracked {
    type Type = TrueType;
}
impl IsCopyConstructible for Tracked {
    type Type = TrueType;
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Pair::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for CopyOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        CopyOnly::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for Moved {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Moved::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for Owner {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Owner::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = copy_only_copies_1.with(|_| ());
    let _ = copy_only_dtors_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = move_assigns_4.with(|_| ());
    let _ = moved_dtors_5.with(|_| ());
}

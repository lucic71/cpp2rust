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
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static made_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub k: i32,
}
impl Key {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Key>>) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Key>) {
        let o = o.as_pointer();
        field!(this, k).write(o.with(|__s| __s.k));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Key>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.k) } < { o.with(|__s| __s.k) });
    }
}
pub fn make_key_3(__return: Ptr<Key>, mut k: i32) {
    (*made_2.with(Value::clone).borrow_mut()).prefix_inc();
    Key::constructor_1(__return.clone(), k);
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = true;
    object!(m, (Map<Key, (Value<Key>, Value<i32>)>), |m| (m.clone())
        .write(Map::new()));
    object!(a, Key::constructor_1(1));
    object!(b, Key::constructor_1(2));
    object!(c, Key::constructor_1(3));
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (a.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(10);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (b.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(20);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (a.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(11);
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_1: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<Ptr< (Value<Key>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((((temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write(
                        Indirection::indirection(
                            (temporary!(
                                __tmp_1,
                                (__tmp_1.as_pointer()).write(Map::find(
                                    (m.as_pointer()).bind_lvalue().as_pointer(),
                                    &(a.as_pointer()).bind_lvalue_const().as_pointer()
                                ))
                            ))
                            .bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.1.as_pointer())
                .bind_lvalue_const())
                .as_pointer()
                .read())
                    == 11) as i32))
                != 0
        }
    };
    ok = {
        ((ok as i32)
            & ((({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (b.as_pointer()).bind_lvalue_const().as_pointer();
                __map
                    .with(|__m| __m.get(&__key))
                    .expect("out of range!")
                    .borrow()
                    .1
                    .as_pointer()
                    .bind_lvalue()
            }
            .read())
                == 20) as i32))
            != 0
    };
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_3: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_3,
            ({ make_key_3(__tmp_3.as_pointer(), 4,) })
        ),)
        {
            (__tmp_2,) => {
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = ((__tmp_2).clone()).bind_lvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            }
        })
        .as_pointer()
        .write(40)
    };
    {
        temporary!(__tmp_5: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_5,
            ({ make_key_3(__tmp_5.as_pointer(), 4,) })
        ),)
        {
            (__tmp_4,) => {
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = ((__tmp_4).clone()).bind_lvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            }
        })
        .as_pointer()
        .write(41)
    };
    ok = {
        ((ok as i32)
            & ((((made_2.with(|rc| *rc.borrow()) == 2) && (moves_1.with(|rc| *rc.borrow()) == 1))
                && (copies_0.with(|rc| *rc.borrow()) == 2)) as i32))
            != 0
    };
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (c.as_pointer()).bind_rvalue().as_pointer();
        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
    })
    .as_pointer()
    .write(30);
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (c.as_pointer()).bind_rvalue().as_pointer();
        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
    })
    .as_pointer()
    .write(31);
    ok = {
        ((ok as i32)
            & ((((moves_1.with(|rc| *rc.borrow()) == 2) && (copies_0.with(|rc| *rc.borrow()) == 2))
                && ({ (*c.borrow()).k } == 3)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((m.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 4_usize) as i32))
            != 0
    };
    {
        temporary!(__tmp_7: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Ptr< (Value<Key>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (((temporary!(
                    __tmp_6,
                    (__tmp_6.as_pointer()).write(
                        Indirection::indirection(
                            (temporary!(
                                __tmp_7,
                                (__tmp_7.as_pointer())
                                    .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
                            ))
                            .bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
                .as_pointer())
                .bind_lvalue_const()
                .as_pointer();
                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
            })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 2)
                && (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (a.as_pointer()).bind_lvalue_const().as_pointer();
                    __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                }
                .read())
                    == 12)) as i32))
            != 0
    };
    let mut first: Ptr<Key> = {
        temporary!(__tmp_9: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<Ptr< (Value<Key>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (((temporary!(
            __tmp_8,
            (__tmp_8.as_pointer()).write(
                Indirection::indirection(
                    (temporary!(
                        __tmp_9,
                        (__tmp_9.as_pointer())
                            .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
                    ))
                    .bind_lvalue_const()
                )
                .as_pointer()
            )
        )
        .read())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p| __p.0.as_pointer())
        .bind_lvalue_const())
        .as_pointer())
    };
    {
        temporary!(__tmp_11: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_11,
            Key::constructor_1(__tmp_11.as_pointer(), 0)
        ),)
        {
            (__tmp_10,) => {
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = ((__tmp_10).clone()).bind_lvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            }
        })
        .as_pointer()
        .write(0)
    };
    ok = { ((ok as i32) & ((moves_1.with(|rc| *rc.borrow()) == 3) as i32)) != 0 };
    {
        temporary!(__tmp_13: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<Ptr< (Value<Key>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (({
                    (((temporary!(
                        __tmp_12,
                        (__tmp_12.as_pointer()).write(
                            Indirection::indirection(
                                (temporary!(
                                    __tmp_13,
                                    (__tmp_13.as_pointer()).write(Map::find(
                                        (m.as_pointer()).bind_lvalue().as_pointer(),
                                        &(a.as_pointer()).bind_lvalue_const().as_pointer()
                                    ))
                                ))
                                .bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p| __p.0.as_pointer())
                    .bind_lvalue_const())
                    .as_pointer())
                } == { (first).clone() }) as i32))
                != 0
        }
    };
    object!(n, (Map<Key, (Value<Key>, Value<i32>)>), |n| {
        Constructor::construct((n.clone()), ((m.as_pointer()).bind_lvalue_const(),))
    });
    ok = { ((ok as i32) & ((copies_0.with(|rc| *rc.borrow()) == (2 + 5)) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((((n.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 5_usize)
                && (({
                    let __map = (n.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (a.as_pointer()).bind_lvalue_const().as_pointer();
                    __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                }
                .read())
                    == 12)) as i32))
            != 0
    };
    {
        temporary!(__tmp_14: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<BidirectionalIterator<(Value<Key>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(Map::erase(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                (temporary!(
                    __tmp_14,
                    (__tmp_14.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &(a.as_pointer()).bind_lvalue_const().as_pointer()
                    ))
                ))
                .bind_parameter_object(),
            ));
        }
    };
    ok = {
        ((ok as i32)
            & ((Map::erase_key(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(b.as_pointer()).bind_lvalue_const().as_pointer(),
            ) == 1_usize) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Map::erase_key(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(b.as_pointer()).bind_lvalue_const().as_pointer(),
            ) == 0_usize) as i32))
            != 0
    };
    {
        temporary!(__tmp_16: Value<BidirectionalIterator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<Ptr< (Value<Key>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((Map::erase_key(
                    (m.as_pointer()).bind_lvalue().as_pointer(),
                    &(((temporary!(
                        __tmp_15,
                        (__tmp_15.as_pointer()).write(
                            Indirection::indirection(
                                (temporary!(
                                    __tmp_16,
                                    (__tmp_16.as_pointer()).write(Map::begin(
                                        (m.as_pointer()).bind_lvalue().as_pointer()
                                    ))
                                ))
                                .bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p| __p.0.as_pointer())
                    .bind_lvalue_const())
                    .as_pointer())
                    .bind_lvalue_const()
                    .as_pointer(),
                ) == 1_usize) as i32))
                != 0
        }
    };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 7) && (moves_1.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((((m.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__m| __m.len())
                == 2_usize)
                && ((n.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__m| __m.len())
                    == 5_usize)) as i32))
            != 0
    };
    let mut sum: i32 = 0;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<Key>, Value<i32>)>),
            |__begin1| (__begin1.clone())
                .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<Key>, Value<i32>)>),
            |__end1| (__end1.clone()).write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<Key>, Value<i32>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            sum += ({
                (((entry).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p| __p.0.as_pointer())
                    .bind_lvalue_const())
                .as_pointer()
                .with(|__s| __s.k)
            } * {
                ((((entry).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p| __p.1.as_pointer())
                    .bind_lvalue_const())
                .as_pointer()
                .read())
            });
        }
    }
    ok = { ((ok as i32) & ((sum == ((3 * 31) + (4 * 41))) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (((copies_0.with(|rc| *rc.borrow()) == 7) && (moves_1.with(|rc| *rc.borrow()) == 3))
                as i32))
            != 0
    };
    printf!(
        b"%d %d %d\n",
        copies_0.with(|rc| *rc.borrow()),
        moves_1.with(|rc| *rc.borrow()),
        made_2.with(|rc| *rc.borrow())
    );
    return if ok { 0 } else { 1 };
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Key {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Key::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Key::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
    let _ = made_2.with(|_| ());
}

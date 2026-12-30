extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static made_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static visits_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, counter: LvalueRef<i32>, mut amount: i32) {
        field!(this, value).write({
            {
                counter.with_mut(|__v| *__v = *__v + amount)
            };
            (counter.read())
        });
        (*made_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn receiver_2(
    m: LvalueRef<Map<i32, CxxPair<i32, Item>>>,
) -> LvalueRef<Map<i32, CxxPair<i32, Item>>> {
    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
    return ((m).clone()).bind_lvalue();
}
pub fn place_3(n: LvalueRef<i32>) -> LvalueRef<i32> {
    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
    return ((n).clone()).bind_lvalue();
}
thread_local!(
    pub static temporary_calls_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Temporary {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub data: Box<[i32]>,
}
impl Temporary {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(5);
        field!(this, data).write(Box::<[_]>::from([6, 7]));
        (*temporary_calls_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(12)]
    pub inner: Temporary,
}
impl Nested {
    pub fn constructor_1(this: Ptr<Self>) {
        Temporary::constructor_1(field_ptr!(this, inner));
    }
}
pub fn make_temporary_5() -> Temporary {
    return {
        let __v: Value<Temporary> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Temporary::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_nested_6() -> Nested {
    return {
        let __v: Value<Nested> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Nested::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Option<Value<Temporary>>,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, ptr)).write(Some(new_object::<Temporary, _, _>(())));
    }
    pub fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return <LvalueRef<Const<i32>>>::bind(field_ptr!(
            (field_ptr!(this, ptr))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Temporary>>| __p.as_pointer()),
            n
        ));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        (field_ptr!(this, ptr)).write(
            (field_ptr!(_a0.as_pointer(), ptr))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Noncopy {
    #[offset(0)]
    pub n: i32,
}
impl Noncopy {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        { Noncopy { n: 5 } }
    }
}
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Held {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i32>,
}
impl Held {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, n: LvalueRef<Const<i32>>) {
        field!(this, ptr).write((n.as_pointer()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, n: Ptr<Box<[i32]>>, mut _a1: i32) {
        field!(this, ptr).write(decay_copy((n).clone().bind_lvalue_const()));
    }
}
impl Default for Held {
    fn default() -> Self {
        {
            Held {
                ptr: Ptr::<i32>::null(),
            }
        }
    }
}
thread_local!(
    pub static global_values_7: Value<Map<i32, CxxPair<i32, i32>>> = {
        let __static: Value<Map<i32, CxxPair<i32, i32>>> = Rc::new(RefCell::new({
            let __v: Value<Map<i32, CxxPair<i32, i32>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(Map::new());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_values_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static global_key_8: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static conditional_key_9: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static owned_key_10: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static global_a_11: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_b_12: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_choose_13: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static global_temporary_14: Value<CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>> =
        Rc::new(RefCell::new({
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = { ({ make_temporary_5() }).n };
                let __map = (global_values_7.with(|v| v.as_pointer()))
                    .bind_lvalue()
                    .as_pointer();
                let __key = (global_key_8.with(|v| v.as_pointer()))
                    .bind_lvalue_const()
                    .as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
);
thread_local!(
    pub static global_conditional_15: Value<
        CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>,
    > = Rc::new(RefCell::new({
        let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __args = {
                if global_choose_13.with(|rc| *rc.borrow()) {
                    (*(*global_a_11.with(Value::clone).borrow_mut()).prefix_inc())
                } else {
                    (*(*global_b_12.with(Value::clone).borrow_mut()).prefix_inc())
                }
            };
            let __map = (global_values_7.with(|v| v.as_pointer()))
                .bind_lvalue()
                .as_pointer();
            let __key = (conditional_key_9.with(|v| v.as_pointer()))
                .bind_lvalue_const()
                .as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                    __args,
                ),
            });
            (__v.as_pointer()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static global_owned_16: Value<CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>> =
        Rc::new(RefCell::new({
            temporary!(__tmp_0: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    let __args = (temporary!(
                        __tmp_0,
                        (__tmp_0.as_pointer()).write(Some(new_object::<Temporary, _, _>(())))
                    ))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Temporary>>| __p.as_pointer())
                    .with(|__s| __s.n);
                    let __map = (global_values_7.with(|v| v.as_pointer()))
                        .bind_lvalue()
                        .as_pointer();
                    let __key = (owned_key_10.with(|v| v.as_pointer()))
                        .bind_lvalue_const()
                        .as_pointer();
                    let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                        first: copy_constructed(__key.clone()),
                        second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                            __args,
                        ),
                    });
                    (__v.as_pointer()).write(CxxPair {
                        first: __it,
                        second: __inserted,
                    })
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (*global_temporary_14.with(Value::clone).borrow()).second })
                && ((temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write(
                        Indirection::indirection(
                            (field_ptr!(global_temporary_14.with(|v| v.as_pointer()), first))
                                .bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.second)
                    == 5))
        )
    };
    {
        temporary!(__tmp_2: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (*global_owned_16.with(Value::clone).borrow()).second })
                && ((temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write(
                        Indirection::indirection(
                            (field_ptr!(global_owned_16.with(|v| v.as_pointer()), first))
                                .bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.second)
                    == 5))
        )
    };
    {
        temporary!(__tmp_3: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((({ (*global_conditional_15.with(Value::clone).borrow()).second })
                && ((temporary!(
                    __tmp_3,
                    (__tmp_3.as_pointer()).write(
                        Indirection::indirection(
                            (field_ptr!(global_conditional_15.with(|v| v.as_pointer()), first))
                                .bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.second)
                    == 1))
                && (global_a_11.with(|rc| *rc.borrow()) == 0))
                && (global_b_12.with(|rc| *rc.borrow()) == 1))
        )
    };
    object!(m, (Map<i32, CxxPair<i32, Item>>), |m| (m.clone())
        .write(Map::new()));
    let key: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    <LvalueRef<i32>>::bind(counter.as_pointer()),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    made_0.with(|rc| *rc.borrow_mut() = 0);
    object!(
        hit,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
        |hit| {
            temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __args = (
                    <LvalueRef<i32>>::bind({
                        let __tmp_5 = ({ place_3(<LvalueRef<i32>>::bind(counter.as_pointer())) })
                            .as_pointer();
                        __tmp_5.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_5
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(2)))),
                );
                let __map = (({
                    receiver_2(<LvalueRef<Map<i32, CxxPair<i32, Item>>>>::bind(
                        m.as_pointer(),
                    ))
                })
                .as_pointer())
                .bind_lvalue()
                .as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (hit.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!(
        ({
            ((((*counter.borrow()) == 4) && (made_0.with(|rc| *rc.borrow()) == 0))
                && (visits_1.with(|rc| *rc.borrow()) == 2))
                && (!({ (*hit.borrow()).second }))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        inserted,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
        |inserted| {
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __args = (
                    <LvalueRef<i32>>::bind({
                        let __tmp_7 = counter.as_pointer();
                        __tmp_7.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_7
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(2)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (inserted.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!(
        ({
            (((*counter.borrow()) == 7) && (made_0.with(|rc| *rc.borrow()) == 1))
                && ({ (*inserted.borrow()).second })
        })
    );
    object!(
        assigned,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
        |assigned| {
            temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __args = (
                    <LvalueRef<i32>>::bind(match ({ 9 }, counter.as_pointer()) {
                        (__tmp_10, __tmp_9) => {
                            __tmp_9.write(__tmp_10);
                            __tmp_9
                        }
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(2)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (assigned.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!(
        ({
            (((*counter.borrow()) == 9) && (made_0.with(|rc| *rc.borrow()) == 1))
                && (!({ (*assigned.borrow()).second }))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        compound,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
        |compound| {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __args = (
                    <LvalueRef<i32>>::bind(match ({ 4 }, counter.as_pointer()) {
                        (__tmp_13, __tmp_12) => {
                            __tmp_12.with_mut(|__v| *__v = (*__v) + __tmp_13);
                            __tmp_12
                        }
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(2)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (compound.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!(
        ({
            (((*counter.borrow()) == 15) && (made_0.with(|rc| *rc.borrow()) == 2))
                && ({ (*compound.borrow()).second })
        })
    );
    {
        temporary!(__tmp_15: Value<Ptr< CxxPair<i32, Item> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<Ptr< CxxPair<i32, Item> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((temporary!(
                __tmp_15,
                (__tmp_15.as_pointer()).write(
                    Indirection::indirection(
                        (field_ptr!(inserted.as_pointer(), first)).bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second.value)
                == 7)
                && ((temporary!(
                    __tmp_16,
                    (__tmp_16.as_pointer()).write(
                        Indirection::indirection(
                            (field_ptr!(compound.as_pointer(), first)).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.second.value)
                    == 15))
        )
    };
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    let mut index: i32 = 0;
    (*key.borrow_mut()).prefix_inc();
    {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    <LvalueRef<i32>>::bind({
                        let __tmp_17 = decay_copy(array.as_pointer().bind_lvalue())
                            .offset(index.postfix_inc());
                        __tmp_17.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_17
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    assert!(
        ({
            ((index == 1) && ((*array.borrow())[(0) as usize] == 4))
                && (made_0.with(|rc| *rc.borrow()) == 3)
        })
    );
    (*key.borrow_mut()).prefix_inc();
    {
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        match (
                            { 5 },
                            decay_copy(array.as_pointer().bind_lvalue())
                                .offset(index.postfix_inc()),
                        ) {
                            (__tmp_20, __tmp_19) => {
                                __tmp_19.write(__tmp_20);
                                __tmp_19
                            }
                        },
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    assert!(
        ({
            ((index == 2) && ((*array.borrow())[(1) as usize] == 8))
                && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    {
                        <LvalueRef<i32>>::bind(
                            match ({ ((*counter.borrow()) + 1) }, counter.as_pointer()) {
                                (__tmp_23, __tmp_22) => {
                                    __tmp_22.write(__tmp_23);
                                    __tmp_22
                                }
                            },
                        )
                    },
                    <RvalueRef<i32>>::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    assert!(({ ((*counter.borrow()) == 16) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(0));
    let mut choose: bool = false;
    {
        temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    <LvalueRef<i32>>::bind(if choose {
                        ({
                            let __tmp_25 = a.as_pointer();
                            __tmp_25.with_mut(|__v| {
                                __v.prefix_inc();
                            });
                            __tmp_25
                        })
                    } else {
                        ({
                            let __tmp_26 = b.as_pointer();
                            __tmp_26.with_mut(|__v| {
                                __v.prefix_inc();
                            });
                            __tmp_26
                        })
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 0) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    choose = true;
    {
        temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    <LvalueRef<i32>>::bind(if choose {
                        ({
                            let __tmp_28 = a.as_pointer();
                            __tmp_28.with_mut(|__v| {
                                __v.prefix_inc();
                            });
                            __tmp_28
                        })
                    } else {
                        ({
                            let __tmp_29 = b.as_pointer();
                            __tmp_29.with_mut(|__v| {
                                __v.prefix_inc();
                            });
                            __tmp_29
                        })
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 1) && ((*b.borrow()) == 1)) && (made_0.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __args = (
                    {
                        <LvalueRef<i32>>::bind({
                            (*counter.borrow_mut()).postfix_inc();
                            counter.as_pointer()
                        })
                    },
                    <RvalueRef<i32>>::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(3)))),
                );
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<Item, CxxAllocator<CxxPair<i32, Item>>, _, _>(
                        __args,
                    ),
                });
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    assert!(({ ((*counter.borrow()) == 17) && (made_0.with(|rc| *rc.borrow()) == 4) }));
    object!(
        unsigned_map,
        (Map<i32, CxxPair<i32, u32>>),
        |unsigned_map| (unsigned_map.clone()).write(Map::new())
    );
    let n: Value<u32> = Rc::new(RefCell::new(!0_u32));
    object!(
        wrapped,
        (CxxPair<BidirectionalIterator<CxxPair<i32, u32>>, bool>),
        |wrapped| {
            let __args = {
                {
                    (*n.borrow_mut()) = { (*n.borrow()).wrapping_add(1_u32) };
                    (*n.borrow())
                }
            };
            let __map = (unsigned_map.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<u32, CxxAllocator<CxxPair<i32, u32>>, _, _>(
                    __args,
                ),
            });
            (wrapped.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    {
        temporary!(__tmp_32: Value<Ptr< CxxPair<i32, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*n.borrow()) == 0_u32)
                    && ((temporary!(
                        __tmp_32,
                        (__tmp_32.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(wrapped.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| __s.second)
                        == 0_u32)
            })
        )
    };
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([255_u8, 0_u8])));
    index = 0;
    (*key.borrow_mut()).prefix_inc();
    object!(
        narrowed,
        (CxxPair<BidirectionalIterator<CxxPair<i32, u32>>, bool>),
        |narrowed| {
            let __args = ({
                match ({ 2 }, {
                    decay_copy(bytes.as_pointer().bind_lvalue()).offset(index.postfix_inc())
                }) {
                    (__tmp_33, __tmp_34) => __tmp_34.with_mut(|__tmp_34| {
                        (*__tmp_34) = (((*__tmp_34) as i32) + __tmp_33) as u8;
                        (*__tmp_34)
                    }),
                }
            } as u32);
            let __map = (unsigned_map.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<u32, CxxAllocator<CxxPair<i32, u32>>, _, _>(
                    __args,
                ),
            });
            (narrowed.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    {
        temporary!(__tmp_35: Value<Ptr< CxxPair<i32, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((index == 1) && (((*bytes.borrow())[(0) as usize] as i32) == 1))
                    && ((temporary!(
                        __tmp_35,
                        (__tmp_35.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(narrowed.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| __s.second)
                        == 1_u32)
            })
        )
    };
    object!(changed, (Map<i32, CxxPair<i32, i32>>), |changed| (changed
        .clone())
    .write(Map::new()));
    ({
        let __map = (changed.as_pointer()).bind_lvalue().as_pointer();
        let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(10);
    let effects: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        erased,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |erased| {
            let __args = {
                {
                    Map::erase_key(
                        (changed.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()).bind_lvalue_const().as_pointer(),
                    );
                    (*(*effects.borrow_mut()).prefix_inc())
                }
            };
            let __map = (changed.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                    __args,
                ),
            });
            (erased.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    {
        temporary!(__tmp_36: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                (((*effects.borrow()) == 1) && ({ (*erased.borrow()).second }))
                    && ((temporary!(
                        __tmp_36,
                        (__tmp_36.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(erased.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| __s.second)
                        == 1)
            })
        )
    };
    object!(
        updated,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |updated| {
            let __args = {
                {
                    ({
                        let __map = (changed.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                    })
                    .as_pointer()
                    .with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    (*(*effects.borrow_mut()).prefix_inc())
                }
            };
            let __map = (changed.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                    __args,
                ),
            });
            (updated.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    {
        temporary!(__tmp_37: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                (((*effects.borrow()) == 2) && (!({ (*updated.borrow()).second })))
                    && ((temporary!(
                        __tmp_37,
                        (__tmp_37.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(updated.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| __s.second)
                        == 2)
            })
        )
    };
    object!(pointers, (Map<i32, CxxPair<i32, Ptr<i32>>>), |pointers| {
        (pointers.clone()).write(Map::new())
    });
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(decay_copy(array.as_pointer().bind_lvalue())));
    object!(
        pointer,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Ptr<i32>>>, bool>),
        |pointer| {
            let __args = {
                {
                    (*p.borrow_mut()) += 1;
                    (*p.borrow()).clone()
                }
            };
            let __map = (pointers.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<
                    Ptr<i32>,
                    CxxAllocator<CxxPair<i32, Ptr<i32>>>,
                    _,
                    _,
                >(__args),
            });
            (pointer.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    {
        temporary!(__tmp_38: Value<Ptr< CxxPair<i32, Ptr< i32 >> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ({ (*p.borrow()).clone() } == {
                    decay_copy(array.as_pointer().bind_lvalue()).offset((1) as isize)
                }) && ({
                    (temporary!(
                        __tmp_38,
                        (__tmp_38.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(pointer.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| __s.second.clone())
                } == { (*p.borrow()).clone() })
            })
        )
    };
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                object!(values, (Map<i32, CxxPair<i32, i32>>), |values| (values
                    .clone())
                .write(Map::new()));
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(decay_copy(
                            keys.as_pointer().bind_lvalue_const(),
                        )));
                        let __end3: Value<Ptr<i32>> = Rc::new(RefCell::new(
                            decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset((6_i64) as isize),
                        ));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            ({
                                let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                                let __key = (k.as_pointer()).bind_lvalue_const().as_pointer();
                                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                            })
                            .as_pointer()
                            .write(42);
                        }
                    }
                }
                let moved: Value<i32> = Rc::new(RefCell::new(0));
                let forwarded: Value<i32> = Rc::new(RefCell::new(0));
                let xvalue: Value<i32> = Rc::new(RefCell::new(0));
                let lvalue: Value<i32> = Rc::new(RefCell::new(0));
                let assigned: Value<i32> = Rc::new(RefCell::new(0));
                let nested: Value<i32> = Rc::new(RefCell::new(0));
                object!(
                    r0,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |r0| {
                        let __args = (({
                            let __tmp_39 = moved.as_pointer();
                            __tmp_39.with_mut(|__v| {
                                __v.prefix_inc();
                            });
                            __tmp_39
                        })
                        .bind_lvalue()
                        .read());
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(0))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (r0.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    r1,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |r1| {
                        let __args = (({
                            let __tmp_40 = forwarded.as_pointer();
                            __tmp_40.with_mut(|__v| {
                                __v.prefix_inc();
                            });
                            __tmp_40
                        })
                        .bind_lvalue()
                        .read());
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(1))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (r1.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    r2,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |r2| {
                        let __args = { (*(*xvalue.borrow_mut()).prefix_inc()) };
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(2))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (r2.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    r3,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |r3| {
                        let __args = { (*(*lvalue.borrow_mut()).prefix_inc()) };
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(3))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (r3.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    r4,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |r4| {
                        let __args = ((match ({ 5 }, assigned.as_pointer()) {
                            (__tmp_42, __tmp_41) => {
                                __tmp_41.write(__tmp_42);
                                __tmp_41
                            }
                        })
                        .bind_lvalue()
                        .read());
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(4))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (r4.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    r5,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |r5| {
                        let __args = ((((match ({ 1 }, nested.as_pointer()) {
                            (__tmp_44, __tmp_43) => {
                                __tmp_43.with_mut(|__v| *__v = (*__v) + __tmp_44);
                                __tmp_43
                            }
                        })
                        .bind_lvalue())
                        .as_pointer())
                        .bind_lvalue()
                        .read());
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(5))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (r5.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                assert!(
                    ({
                        ((((((*moved.borrow()) == 1) && ((*forwarded.borrow()) == 1))
                            && ((*xvalue.borrow()) == 1))
                            && ((*lvalue.borrow()) == 1))
                            && ((*assigned.borrow()) == 5))
                            && ((*nested.borrow()) == 1)
                    })
                );
                assert!(
                    ((((((({ (*r0.borrow()).second } as i32) == (!(hit != 0) as i32))
                        && (({ (*r1.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*r2.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*r3.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*r4.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*r5.borrow()).second } as i32) == (!(hit != 0) as i32)))
                );
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(decay_copy(
                        keys.as_pointer().bind_lvalue_const(),
                    )));
                    let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new(
                        decay_copy(keys.as_pointer().bind_lvalue_const()).offset((6_i64) as isize),
                    ));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let k: Value<i32> = Rc::new(RefCell::new(((*__begin2.borrow()).read())));
                        assert!(
                            (({
                                let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                                let __key = (k.as_pointer()).bind_lvalue_const().as_pointer();
                                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                            }
                            .read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((*k.borrow()) == 4) { 5 } else { 1 }
                                }))
                        );
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(selected, (Map<i32, CxxPair<i32, Item>>), |selected| {
                                (selected.clone()).write(Map::new())
                            });
                            let keys: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                            if (hit != 0) {
                                {
                                    let __begin4: Value<Ptr<i32>> = Rc::new(RefCell::new(
                                        decay_copy(keys.as_pointer().bind_lvalue_const()),
                                    ));
                                    let __end4: Value<Ptr<i32>> = Rc::new(RefCell::new(
                                        decay_copy(keys.as_pointer().bind_lvalue_const())
                                            .offset((3_i64) as isize),
                                    ));
                                    'loop_: for _ in Iterator::new(
                                        (__begin4.as_pointer()).bind_lvalue(),
                                        (__end4.as_pointer()).bind_lvalue_const(),
                                    ) {
                                        let k: Value<i32> =
                                            Rc::new(RefCell::new(((*__begin4.borrow()).read())));
                                        field!(
                                            ({
                                                let __map = (selected.as_pointer())
                                                    .bind_lvalue()
                                                    .as_pointer();
                                                let __key = (k.as_pointer())
                                                    .bind_lvalue_const()
                                                    .as_pointer();
                                                __map.with_mut(|__m| {
                                                    __m.subscript(__key, || {
                                                        <Item>::default_constructed()
                                                    })
                                                })
                                            })
                                            .as_pointer(),
                                            value
                                        )
                                        .write(42);
                                    }
                                }
                            }
                            let a: Value<i32> = Rc::new(RefCell::new(0));
                            let b: Value<i32> = Rc::new(RefCell::new(0));
                            let c: Value<i32> = Rc::new(RefCell::new(0));
                            let d: Value<i32> = Rc::new(RefCell::new(0));
                            let e: Value<i32> = Rc::new(RefCell::new(0));
                            let f: Value<i32> = Rc::new(RefCell::new(0));
                            object!(
                                prefix,
                                (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
                                |prefix| {
                                    temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __args = (
                                            <LvalueRef<i32>>::bind(if (choose != 0) {
                                                ({
                                                    let __tmp_45 = a.as_pointer();
                                                    __tmp_45.with_mut(|__v| {
                                                        __v.prefix_inc();
                                                    });
                                                    __tmp_45
                                                })
                                            } else {
                                                ({
                                                    let __tmp_46 = b.as_pointer();
                                                    __tmp_46.with_mut(|__v| {
                                                        __v.prefix_inc();
                                                    });
                                                    __tmp_46
                                                })
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(
                                                __tmp_47 = Rc::new(RefCell::new(2))
                                            )),
                                        );
                                        let __map =
                                            (selected.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (decay_copy(keys.as_pointer().bind_lvalue_const())
                                                .offset(0))
                                            .bind_lvalue_const()
                                            .as_pointer();
                                        let (__it, __inserted) =
                                            Map::emplace(__map, &__key, || CxxPair {
                                                first: copy_constructed(__key.clone()),
                                                second: map_emplace_constructed::<
                                                    Item,
                                                    CxxAllocator<CxxPair<i32, Item>>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ),
                                            });
                                        (prefix.clone()).write(CxxPair {
                                            first: __it,
                                            second: __inserted,
                                        })
                                    }
                                }
                            );
                            object!(
                                assignment,
                                (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
                                |assignment| {
                                    temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __args = (
                                            <LvalueRef<i32>>::bind(if (choose != 0) {
                                                (match ({ 5 }, c.as_pointer()) {
                                                    (__tmp_49, __tmp_48) => {
                                                        __tmp_48.write(__tmp_49);
                                                        __tmp_48
                                                    }
                                                })
                                            } else {
                                                (match ({ 6 }, d.as_pointer()) {
                                                    (__tmp_51, __tmp_50) => {
                                                        __tmp_50.write(__tmp_51);
                                                        __tmp_50
                                                    }
                                                })
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(
                                                __tmp_52 = Rc::new(RefCell::new(2))
                                            )),
                                        );
                                        let __map =
                                            (selected.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (decay_copy(keys.as_pointer().bind_lvalue_const())
                                                .offset(1))
                                            .bind_lvalue_const()
                                            .as_pointer();
                                        let (__it, __inserted) =
                                            Map::emplace(__map, &__key, || CxxPair {
                                                first: copy_constructed(__key.clone()),
                                                second: map_emplace_constructed::<
                                                    Item,
                                                    CxxAllocator<CxxPair<i32, Item>>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ),
                                            });
                                        (assignment.clone()).write(CxxPair {
                                            first: __it,
                                            second: __inserted,
                                        })
                                    }
                                }
                            );
                            object!(
                                compound,
                                (CxxPair<BidirectionalIterator<CxxPair<i32, Item>>, bool>),
                                |compound| {
                                    temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __args = (
                                            <LvalueRef<i32>>::bind(if (choose != 0) {
                                                (match ({ 1 }, e.as_pointer()) {
                                                    (__tmp_54, __tmp_53) => {
                                                        __tmp_53.with_mut(|__v| {
                                                            *__v = (*__v) + __tmp_54
                                                        });
                                                        __tmp_53
                                                    }
                                                })
                                            } else {
                                                (match ({ 2 }, f.as_pointer()) {
                                                    (__tmp_56, __tmp_55) => {
                                                        __tmp_55.with_mut(|__v| {
                                                            *__v = (*__v) + __tmp_56
                                                        });
                                                        __tmp_55
                                                    }
                                                })
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(
                                                __tmp_57 = Rc::new(RefCell::new(2))
                                            )),
                                        );
                                        let __map =
                                            (selected.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (decay_copy(keys.as_pointer().bind_lvalue_const())
                                                .offset(2))
                                            .bind_lvalue_const()
                                            .as_pointer();
                                        let (__it, __inserted) =
                                            Map::emplace(__map, &__key, || CxxPair {
                                                first: copy_constructed(__key.clone()),
                                                second: map_emplace_constructed::<
                                                    Item,
                                                    CxxAllocator<CxxPair<i32, Item>>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ),
                                            });
                                        (compound.clone()).write(CxxPair {
                                            first: __it,
                                            second: __inserted,
                                        })
                                    }
                                }
                            );
                            assert!(
                                ({
                                    ((*a.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*b.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 1 } else { 3 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*c.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 5 } else { 7 })
                                        } else {
                                            0
                                        }))
                                        && ((*d.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 6 } else { 8 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*e.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*f.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 2 } else { 4 })
                                            }))
                                })
                            );
                            assert!(
                                (((({ (*prefix.borrow()).second } as i32)
                                    == (!(hit != 0) as i32))
                                    && (({ (*assignment.borrow()).second } as i32)
                                        == (!(hit != 0) as i32)))
                                    && (({ (*compound.borrow()).second } as i32)
                                        == (!(hit != 0) as i32)))
                            );
                            {
                                temporary!(__tmp_58: Value<Ptr< CxxPair<i32, Item> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                assert!(
                                    ((temporary!(
                                        __tmp_58,
                                        (__tmp_58.as_pointer()).write(
                                            Indirection::indirection(
                                                (field_ptr!(prefix.as_pointer(), first))
                                                    .bind_lvalue_const()
                                            )
                                            .as_pointer()
                                        )
                                    )
                                    .read())
                                    .with(|__s| __s.second.value)
                                        == (if (hit != 0) { 42 } else { 3 }))
                                )
                            };
                            {
                                temporary!(__tmp_59: Value<Ptr< CxxPair<i32, Item> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                assert!(
                                    ((temporary!(
                                        __tmp_59,
                                        (__tmp_59.as_pointer()).write(
                                            Indirection::indirection(
                                                (field_ptr!(assignment.as_pointer(), first))
                                                    .bind_lvalue_const()
                                            )
                                            .as_pointer()
                                        )
                                    )
                                    .read())
                                    .with(|__s| __s.second.value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 7 } else { 8 }
                                        }))
                                )
                            };
                            {
                                temporary!(__tmp_60: Value<Ptr< CxxPair<i32, Item> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                assert!(
                                    ((temporary!(
                                        __tmp_60,
                                        (__tmp_60.as_pointer()).write(
                                            Indirection::indirection(
                                                (field_ptr!(compound.as_pointer(), first))
                                                    .bind_lvalue_const()
                                            )
                                            .as_pointer()
                                        )
                                    )
                                    .read())
                                    .with(|__s| __s.second.value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 3 } else { 4 }
                                        }))
                                )
                            };
                        }
                        choose.prefix_inc();
                    }
                }
                object!(values, (Map<i32, CxxPair<i32, i32>>), |values| (values
                    .clone())
                .write(Map::new()));
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(decay_copy(
                            keys.as_pointer().bind_lvalue_const(),
                        )));
                        let __end3: Value<Ptr<i32>> = Rc::new(RefCell::new(
                            decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset((3_i64) as isize),
                        ));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            ({
                                let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                                let __key = (k.as_pointer()).bind_lvalue_const().as_pointer();
                                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                            })
                            .as_pointer()
                            .write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                object!(
                    member,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |member| {
                        let __args = { ({ make_temporary_5() }).n };
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(0))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (member.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    nested,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |nested| {
                        let __args = { ({ make_nested_6() }).inner.n };
                        let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (decay_copy(keys.as_pointer().bind_lvalue_const()).offset(1))
                            .bind_lvalue_const()
                            .as_pointer();
                        let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                            first: copy_constructed(__key.clone()),
                            second: map_emplace_constructed::<
                                i32,
                                CxxAllocator<CxxPair<i32, i32>>,
                                _,
                                _,
                            >(__args),
                        });
                        (nested.clone()).write(CxxPair {
                            first: __it,
                            second: __inserted,
                        })
                    }
                );
                object!(
                    element,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |element| {
                        temporary!(__tmp_61: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = (array_elem!(
                                temporary!(
                                    __tmp_61 = Rc::new(RefCell::new(({ make_temporary_5() })))
                                ),
                                data,
                                index.postfix_inc()
                            )
                            .read());
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(2))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (element.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                assert!(
                    ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 3)) && (index == 1))
                );
                assert!(
                    (((({ (*member.borrow()).second } as i32) == (!(hit != 0) as i32))
                        && (({ (*nested.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*element.borrow()).second } as i32) == (!(hit != 0) as i32)))
                );
                {
                    temporary!(__tmp_62: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_63: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_64: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    assert!(
                        ((((temporary!(
                            __tmp_62,
                            (__tmp_62.as_pointer()).write(
                                Indirection::indirection(
                                    (field_ptr!(member.as_pointer(), first)).bind_lvalue_const()
                                )
                                .as_pointer()
                            )
                        )
                        .read())
                        .with(|__s| __s.second)
                            == (if (hit != 0) { 42 } else { 5 }))
                            && ((temporary!(
                                __tmp_63,
                                (__tmp_63.as_pointer()).write(
                                    Indirection::indirection(
                                        (field_ptr!(nested.as_pointer(), first))
                                            .bind_lvalue_const()
                                    )
                                    .as_pointer()
                                )
                            )
                            .read())
                            .with(|__s| __s.second)
                                == (if (hit != 0) { 42 } else { 5 })))
                            && ((temporary!(
                                __tmp_64,
                                (__tmp_64.as_pointer()).write(
                                    Indirection::indirection(
                                        (field_ptr!(element.as_pointer(), first))
                                            .bind_lvalue_const()
                                    )
                                    .as_pointer()
                                )
                            )
                            .read())
                            .with(|__s| __s.second)
                                == (if (hit != 0) { 42 } else { 6 })))
                    )
                };
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(references, (Map<i32, CxxPair<i32, Held>>), |references| {
                                (references.clone()).write(Map::new())
                            });
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __v: Value<
                                        CxxPair<BidirectionalIterator<CxxPair<i32, Held>>, bool>,
                                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        let __args =
                                            (<LvalueRef<i32>>::bind(ordinary.as_pointer()),);
                                        let __map =
                                            (references.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (key.as_pointer()).bind_lvalue_const().as_pointer();
                                        let (__it, __inserted) =
                                            Map::emplace(__map, &__key, || CxxPair {
                                                first: copy_constructed(__key.clone()),
                                                second: map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<CxxPair<i32, Held>>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ),
                                            });
                                        (__v.as_pointer()).write(CxxPair {
                                            first: __it,
                                            second: __inserted,
                                        })
                                    };
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_66: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_68: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<
                                            CxxPair<
                                                BidirectionalIterator<CxxPair<i32, Held>>,
                                                bool,
                                            >,
                                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __args =
                                                (<RvalueRef<i32>>::bind(if (choose != 0) {
                                                    (match temporary!(
                                                        __tmp_66 = Rc::new(RefCell::new(
                                                            ({ make_nested_6() })
                                                        ))
                                                    ) {
                                                        __tmp_65 => field_ptr!(
                                                            field_ptr!(__tmp_65, inner),
                                                            n
                                                        ),
                                                    })
                                                } else {
                                                    decay_copy(
                                                        (match temporary!(
                                                            __tmp_68 = Rc::new(RefCell::new(
                                                                ({ make_temporary_5() })
                                                            ))
                                                        ) {
                                                            __tmp_67 => field_ptr!(__tmp_67, data),
                                                        })
                                                        .bind_lvalue(),
                                                    )
                                                    .offset((index.postfix_inc()) as isize)
                                                }),);
                                            let __map = (references.as_pointer())
                                                .bind_lvalue()
                                                .as_pointer();
                                            let __key =
                                                (key.as_pointer()).bind_lvalue_const().as_pointer();
                                            let (__it, __inserted) =
                                                Map::emplace(__map, &__key, || CxxPair {
                                                    first: copy_constructed(__key.clone()),
                                                    second: map_emplace_constructed::<
                                                        Held,
                                                        CxxAllocator<CxxPair<i32, Held>>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    ),
                                                });
                                            (__v.as_pointer()).write(CxxPair {
                                                first: __it,
                                                second: __inserted,
                                            })
                                        };
                                    };
                                    value = (({
                                        let __map =
                                            (references.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (key.as_pointer()).bind_lvalue_const().as_pointer();
                                        __map.with_mut(|__m| {
                                            __m.subscript(__key, || <Held>::default_constructed())
                                        })
                                    })
                                    .as_pointer()
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(arrays, (Map<i32, CxxPair<i32, Held>>), |arrays| (arrays
                                .clone())
                            .write(Map::new()));
                            let ordinary_array: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([9, 10])));
                            if (hit != 0) {
                                {
                                    let __v: Value<
                                        CxxPair<BidirectionalIterator<CxxPair<i32, Held>>, bool>,
                                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        let __args = {
                                            let __v: Value<Held> = Rc::new(RefCell::new(
                                                ZeroInitialization::zero_init(),
                                            ));
                                            Held::constructor_3(
                                                __v.as_pointer(),
                                                ordinary_array.as_pointer(),
                                                0,
                                            );
                                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                        };
                                        let __map =
                                            (arrays.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (key.as_pointer()).bind_lvalue_const().as_pointer();
                                        let (__it, __inserted) =
                                            Map::emplace(__map, &__key, || CxxPair {
                                                first: copy_constructed(__key.clone()),
                                                second: map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<CxxPair<i32, Held>>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ),
                                            });
                                        (__v.as_pointer()).write(CxxPair {
                                            first: __it,
                                            second: __inserted,
                                        })
                                    };
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            {
                                temporary!(__tmp_70: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_72: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<
                                            CxxPair<
                                                BidirectionalIterator<CxxPair<i32, Held>>,
                                                bool,
                                            >,
                                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __args = (
                                                if (choose != 0) {
                                                    (match temporary!(
                                                        __tmp_70 = Rc::new(RefCell::new(
                                                            ({ make_nested_6() })
                                                        ))
                                                    ) {
                                                        __tmp_69 => field_ptr!(
                                                            field_ptr!(__tmp_69, inner),
                                                            data
                                                        ),
                                                    })
                                                } else {
                                                    (match temporary!(
                                                        __tmp_72 = Rc::new(RefCell::new(
                                                            ({ make_temporary_5() })
                                                        ))
                                                    ) {
                                                        __tmp_71 => field_ptr!(__tmp_71, data),
                                                    })
                                                },
                                                <RvalueRef<i32>>::bind(temporary!(
                                                    __tmp_73 = Rc::new(RefCell::new(0))
                                                )),
                                            );
                                            let __map =
                                                (arrays.as_pointer()).bind_lvalue().as_pointer();
                                            let __key =
                                                (key.as_pointer()).bind_lvalue_const().as_pointer();
                                            let (__it, __inserted) =
                                                Map::emplace(__map, &__key, || CxxPair {
                                                    first: copy_constructed(__key.clone()),
                                                    second: map_emplace_constructed::<
                                                        Held,
                                                        CxxAllocator<CxxPair<i32, Held>>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    ),
                                                });
                                            (__v.as_pointer()).write(CxxPair {
                                                first: __it,
                                                second: __inserted,
                                            })
                                        };
                                    };
                                    value = (elem!(
                                        ({
                                            let __map =
                                                (arrays.as_pointer()).bind_lvalue().as_pointer();
                                            let __key =
                                                (key.as_pointer()).bind_lvalue_const().as_pointer();
                                            __map.with_mut(|__m| {
                                                __m.subscript(__key, || {
                                                    <Held>::default_constructed()
                                                })
                                            })
                                        })
                                        .as_pointer()
                                        .with(|__s| __s.ptr.clone()),
                                        1
                                    )
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (value == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                object!(values, (Map<i32, CxxPair<i32, i32>>), |values| (values
                    .clone())
                .write(Map::new()));
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(decay_copy(
                            keys.as_pointer().bind_lvalue_const(),
                        )));
                        let __end3: Value<Ptr<i32>> = Rc::new(RefCell::new(
                            decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset((6_i64) as isize),
                        ));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            ({
                                let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                                let __key = (k.as_pointer()).bind_lvalue_const().as_pointer();
                                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                            })
                            .as_pointer()
                            .write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_4.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                object!(
                    arrow,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |arrow| {
                        temporary!(__tmp_74: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = (temporary!(
                                __tmp_74,
                                (__tmp_74.as_pointer())
                                    .write(Some(new_object::<Temporary, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Temporary>>| __p.as_pointer())
                            .with(|__s| __s.n);
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(0))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (arrow.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                object!(
                    nested,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |nested| {
                        temporary!(__tmp_75: Value<Option<Value<Nested>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = (temporary!(
                                __tmp_75,
                                (__tmp_75.as_pointer()).write(Some(new_object::<Nested, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Nested>>| __p.as_pointer())
                            .with(|__s| __s.inner.n);
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(1))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (nested.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                object!(
                    element,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |element| {
                        temporary!(__tmp_76: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = (array_elem!(
                                (temporary!(
                                    __tmp_76,
                                    (__tmp_76.as_pointer()).write(Some(new_object::<
                                        Temporary,
                                        _,
                                        _,
                                    >(
                                        ()
                                    )))
                                ))
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Temporary>>| __p.as_pointer()),
                                data,
                                index.postfix_inc()
                            )
                            .read());
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(2))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (element.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                object!(
                    get,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |get| {
                        temporary!(__tmp_77: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = (temporary!(
                                __tmp_77,
                                (__tmp_77.as_pointer())
                                    .write(Some(new_object::<Temporary, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Temporary>>| __p.as_pointer())
                            .with(|__s| __s.n);
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(3))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (get.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                object!(
                    deref,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |deref| {
                        temporary!(__tmp_78: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = ((temporary!(
                                __tmp_78,
                                (__tmp_78.as_pointer())
                                    .write(Some(new_object::<Temporary, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Temporary>>| __p.as_pointer())
                            .bind_lvalue())
                            .as_pointer()
                            .with(|__s| (__s).n);
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(4))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (deref.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                object!(
                    indirect,
                    (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
                    |indirect| {
                        temporary!(__tmp_80: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_79: Value<Option<Value<Option<Value<Temporary>>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __args = ((((temporary!(
                                __tmp_79,
                                (__tmp_79.as_pointer()).write(Some(new_object::<
                                    Option<Value<Temporary>>,
                                    _,
                                    _,
                                >(
                                    (
                                    <RvalueRef<Option<Value<Temporary>>>>::bind(temporary!(
                                        __tmp_80,
                                        (__tmp_80.as_pointer()).write(Some(new_object::<
                                            Temporary,
                                            _,
                                            _,
                                        >(
                                            ()
                                        )))
                                    )),
                                )
                                )))
                            ))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Option<Value<Temporary>>>>| __p.as_pointer())
                            .bind_lvalue())
                            .as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Temporary>>| __p.as_pointer())
                            .bind_lvalue())
                            .as_pointer()
                            .with(|__s| (__s).n);
                            let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (decay_copy(keys.as_pointer().bind_lvalue_const())
                                .offset(5))
                            .bind_lvalue_const()
                            .as_pointer();
                            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                                first: copy_constructed(__key.clone()),
                                second: map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<CxxPair<i32, i32>>,
                                    _,
                                    _,
                                >(__args),
                            });
                            (indirect.clone()).write(CxxPair {
                                first: __it,
                                second: __inserted,
                            })
                        }
                    }
                );
                assert!(
                    ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 6)) && (index == 1))
                );
                assert!(
                    ((((((({ (*arrow.borrow()).second } as i32) == (!(hit != 0) as i32))
                        && (({ (*nested.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*element.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*get.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*deref.borrow()).second } as i32) == (!(hit != 0) as i32)))
                        && (({ (*indirect.borrow()).second } as i32) == (!(hit != 0) as i32)))
                );
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(decay_copy(
                        keys.as_pointer().bind_lvalue_const(),
                    )));
                    let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new(
                        decay_copy(keys.as_pointer().bind_lvalue_const()).offset((6_i64) as isize),
                    ));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let k: Value<i32> = Rc::new(RefCell::new(((*__begin2.borrow()).read())));
                        assert!(
                            (({
                                let __map = (values.as_pointer()).bind_lvalue().as_pointer();
                                let __key = (k.as_pointer()).bind_lvalue_const().as_pointer();
                                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                            }
                            .read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((*k.borrow()) == 2) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(references, (Map<i32, CxxPair<i32, Held>>), |references| {
                                (references.clone()).write(Map::new())
                            });
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __v: Value<
                                        CxxPair<BidirectionalIterator<CxxPair<i32, Held>>, bool>,
                                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        let __args =
                                            (<LvalueRef<i32>>::bind(ordinary.as_pointer()),);
                                        let __map =
                                            (references.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (key.as_pointer()).bind_lvalue_const().as_pointer();
                                        let (__it, __inserted) =
                                            Map::emplace(__map, &__key, || CxxPair {
                                                first: copy_constructed(__key.clone()),
                                                second: map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<CxxPair<i32, Held>>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                ),
                                            });
                                        (__v.as_pointer()).write(CxxPair {
                                            first: __it,
                                            second: __inserted,
                                        })
                                    };
                                };
                            }
                            before = temporary_calls_4.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_81: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_82: Value<Option<Value<Temporary>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<
                                            CxxPair<
                                                BidirectionalIterator<CxxPair<i32, Held>>,
                                                bool,
                                            >,
                                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __args =
                                                (<LvalueRef<i32>>::bind(if (choose != 0) {
                                                    (field_ptr!(
                                                        (temporary!(
                                                            __tmp_81,
                                                            (__tmp_81.as_pointer()).write(Some(
                                                                new_object::<Temporary, _, _>(())
                                                            ))
                                                        ))
                                                        .bind_lvalue_const()
                                                        .as_pointer()
                                                        .with(|__p: &Option<Value<Temporary>>| __p
                                                            .as_pointer()),
                                                        n
                                                    ))
                                                } else {
                                                    (decay_copy(
                                                        field_ptr!(
                                                            (temporary!(
                                                                __tmp_82,
                                                                (__tmp_82.as_pointer()).write(
                                                                    Some(new_object::<
                                                                        Temporary,
                                                                        _,
                                                                        _,
                                                                    >(
                                                                        ()
                                                                    ))
                                                                )
                                                            ))
                                                            .bind_lvalue_const()
                                                            .as_pointer()
                                                            .with(
                                                                |__p: &Option<Value<Temporary>>| {
                                                                    __p.as_pointer()
                                                                }
                                                            ),
                                                            data
                                                        )
                                                        .bind_lvalue(),
                                                    )
                                                    .offset((index.postfix_inc()) as isize))
                                                }),);
                                            let __map = (references.as_pointer())
                                                .bind_lvalue()
                                                .as_pointer();
                                            let __key =
                                                (key.as_pointer()).bind_lvalue_const().as_pointer();
                                            let (__it, __inserted) =
                                                Map::emplace(__map, &__key, || CxxPair {
                                                    first: copy_constructed(__key.clone()),
                                                    second: map_emplace_constructed::<
                                                        Held,
                                                        CxxAllocator<CxxPair<i32, Held>>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    ),
                                                });
                                            (__v.as_pointer()).write(CxxPair {
                                                first: __it,
                                                second: __inserted,
                                            })
                                        };
                                    };
                                    value = (({
                                        let __map =
                                            (references.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (key.as_pointer()).bind_lvalue_const().as_pointer();
                                        __map.with_mut(|__m| {
                                            __m.subscript(__key, || <Held>::default_constructed())
                                        })
                                    })
                                    .as_pointer()
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_4.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(owners, (Map<i32, CxxPair<i32, Held>>), |owners| (owners
                                .clone())
                            .write(Map::new()));
                            {
                                temporary!(__tmp_83: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<
                                            CxxPair<
                                                BidirectionalIterator<CxxPair<i32, Held>>,
                                                bool,
                                            >,
                                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __args = ((({
                                                Owner::value(LvalueRef::bind(temporary!(
                                                    __tmp_83,
                                                    Owner::constructor_1(__tmp_83.as_pointer())
                                                )))
                                            })
                                            .clone())
                                            .bind_lvalue_const(),);
                                            let __map =
                                                (owners.as_pointer()).bind_lvalue().as_pointer();
                                            let __key =
                                                (key.as_pointer()).bind_lvalue_const().as_pointer();
                                            let (__it, __inserted) =
                                                Map::emplace(__map, &__key, || CxxPair {
                                                    first: copy_constructed(__key.clone()),
                                                    second: map_emplace_constructed::<
                                                        Held,
                                                        CxxAllocator<CxxPair<i32, Held>>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    ),
                                                });
                                            (__v.as_pointer()).write(CxxPair {
                                                first: __it,
                                                second: __inserted,
                                            })
                                        };
                                    };
                                    value = (({
                                        let __map =
                                            (owners.as_pointer()).bind_lvalue().as_pointer();
                                        let __key =
                                            (key.as_pointer()).bind_lvalue_const().as_pointer();
                                        __map.with_mut(|__m| {
                                            __m.subscript(__key, || <Held>::default_constructed())
                                        })
                                    })
                                    .as_pointer()
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!((value == 5));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    object!(
        move_only,
        (Map<i32, CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>),
        |move_only| (move_only.clone()).write(Map::new())
    );
    object!(
        move_new,
        (CxxPair<BidirectionalIterator<CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>, bool>),
        |move_new| {
            temporary!(__tmp_84: Value<Option<Value<Noncopy>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __args = (
                    <RvalueRef<Option<Value<Noncopy>>>>::bind(temporary!(
                        __tmp_84,
                        (__tmp_84.as_pointer()).write(Some(new_object::<Noncopy, _, _>(())))
                    )),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(7)))),
                );
                let __map = (move_only.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<
                        CxxPair<Option<Value<Noncopy>>, i32>,
                        CxxAllocator<CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>,
                        _,
                        _,
                    >(__args),
                });
                (move_new.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    object!(
        move_hit,
        (CxxPair<BidirectionalIterator<CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>, bool>),
        |move_hit| {
            temporary!(__tmp_86: Value<Option<Value<Noncopy>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __args = (
                    <RvalueRef<Option<Value<Noncopy>>>>::bind(temporary!(
                        __tmp_86,
                        (__tmp_86.as_pointer()).write(Some(new_object::<Noncopy, _, _>(())))
                    )),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_87 = Rc::new(RefCell::new(9)))),
                );
                let __map = (move_only.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                    first: copy_constructed(__key.clone()),
                    second: map_emplace_constructed::<
                        CxxPair<Option<Value<Noncopy>>, i32>,
                        CxxAllocator<CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>,
                        _,
                        _,
                    >(__args),
                });
                (move_hit.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!((({ (*move_new.borrow()).second }) && (!({ (*move_hit.borrow()).second }))));
    {
        temporary!(__tmp_88: Value<Ptr< CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<Ptr< CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((field_ptr!(
                field_ptr!(
                    (temporary!(
                        __tmp_88,
                        (__tmp_88.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(move_new.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read()),
                    second
                ),
                first
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Noncopy>>| __p.as_pointer())
            .with(|__s| __s.n)
                == 5)
                && ((temporary!(
                    __tmp_89,
                    (__tmp_89.as_pointer()).write(
                        Indirection::indirection(
                            (field_ptr!(move_hit.as_pointer(), first)).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.second.second)
                    == 7))
        )
    };
    object!(strings, (Map<i32, CxxPair<i32, Vec<i8>>>), |strings| {
        (strings.clone()).write(Map::new())
    });
    object!(text, (Vec<i8>), |text| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"value").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (text.clone()).write(__bytes)
    });
    {
        let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Vec<i8>>>, bool>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            let __args = (Ptr::<Box<[i8]>>::from_string_literal(b"original"),);
            let __map = (strings.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<Vec<i8>, CxxAllocator<CxxPair<i32, Vec<i8>>>, _, _>(
                    __args,
                ),
            });
            (__v.as_pointer()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        };
    };
    object!(
        string_hit,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Vec<i8>>>, bool>),
        |string_hit| {
            let __args = (((({
                {
                    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
                    text.as_pointer()
                }
            })
            .bind_lvalue())
            .clone())
            .bind_rvalue(),);
            let __map = (strings.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<Vec<i8>, CxxAllocator<CxxPair<i32, Vec<i8>>>, _, _>(
                    __args,
                ),
            });
            (string_hit.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    assert!(
        (((visits_1.with(|rc| *rc.borrow()) == 3) && (!({ (*string_hit.borrow()).second })))
            && ((text.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"value").bind_lvalue_const()
                ))
                .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        string_new,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Vec<i8>>>, bool>),
        |string_new| {
            let __args = (((({
                {
                    (*visits_1.with(Value::clone).borrow_mut()).prefix_inc();
                    text.as_pointer()
                }
            })
            .bind_lvalue())
            .clone())
            .bind_rvalue(),);
            let __map = (strings.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<Vec<i8>, CxxAllocator<CxxPair<i32, Vec<i8>>>, _, _>(
                    __args,
                ),
            });
            (string_new.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    {
        temporary!(__tmp_90: Value<Ptr< CxxPair<i32, Vec<i8>> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((visits_1.with(|rc| *rc.borrow()) == 4) && ({ (*string_new.borrow()).second }))
                && ((field_ptr!(
                    (temporary!(
                        __tmp_90,
                        (__tmp_90.as_pointer()).write(
                            Indirection::indirection(
                                (field_ptr!(string_new.as_pointer(), first)).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read()),
                    second
                ))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"value").bind_lvalue_const()
                ))
                .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
        )
    };
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for Temporary {
    fn construct_from(mut p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Temporary::constructor_1(__p.clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Self>>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Self>>>,
        mut p: Ptr<Self>,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Item::constructor_2(
                __p.clone(),
                ((args_2.as_pointer()).clone()).bind_lvalue(),
                (args_3.read()),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<CxxPair<i32, Self>>, (LvalueRef<i32>,), OrphanRuleMarker>
    for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Self>>>,
        mut p: Ptr<Self>,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(
                __p.clone(),
                ((args.as_pointer()).clone()).bind_lvalue_const(),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<CxxPair<i32, Self>>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Self>>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(
                __p.clone(),
                ((args.as_pointer()).clone()).bind_lvalue_const(),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Self>>,
        (Ptr<Box<[i32]>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Self>>>,
        mut p: Ptr<Self>,
        __args: (Ptr<Box<[i32]>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_3(__p.clone(), (args_2).clone(), (args_3.read()));
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Nested {
    fn construct_from(mut p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Nested::constructor_1(__p.clone());
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Option<Value<Temporary>>>,), OrphanRuleMarker>
    for Option<Value<Temporary>>
{
    fn construct_from(
        mut p: Ptr<Option<Value<Temporary>>>,
        __args: (RvalueRef<Option<Value<Temporary>>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Option<Value<Temporary>>>();
            (__p.clone()).write(
                ((args.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(Option::take),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Self>>,
        (LvalueRef<Const<i32>>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Self>>>,
        mut p: Ptr<Self>,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(
                __p.clone(),
                ((args.as_pointer()).clone()).bind_lvalue_const(),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>,
        (RvalueRef<Option<Value<Noncopy>>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for CxxPair<Option<Value<Noncopy>>, i32>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, CxxPair<Option<Value<Noncopy>>, i32>>>>,
        mut p: Ptr<CxxPair<Option<Value<Noncopy>>, i32>>,
        __args: (RvalueRef<Option<Value<Noncopy>>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxPair<Option<Value<Noncopy>>, i32>>();
            {
                <Option<Value<Noncopy>> as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__p.clone()), first),
                    (((args_2.as_pointer()).clone()).bind_rvalue(),),
                );
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__p.clone()), second),
                    (args_3.read()),
                )
            };
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Noncopy {
    fn construct_from(mut p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(<Self>::default());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Vec<i8>>>,
        (Ptr<Box<[i8]>>,),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Vec<i8>>>>,
        mut p: Ptr<Vec<i8>>,
        __args: (Ptr<Box<[i8]>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            {
                let mut __bytes = (decay_copy((args).clone().bind_lvalue_const())).to_c_bytes();
                __bytes.push(0);
                (__p.clone()).write(__bytes)
            };
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Vec<i8>>>,
        (RvalueRef<Vec<i8>>,),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Vec<i8>>>>,
        mut p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(
                ((args.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(|__v| std::mem::replace(__v, vec![0])),
            );
            __p
        });
    }
}
impl Constructor<()> for Item {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl ConstructibleFrom<(RvalueRef<Option<Value<Noncopy>>>,), OrphanRuleMarker>
    for Option<Value<Noncopy>>
{
    fn construct_from(
        mut p: Ptr<Option<Value<Noncopy>>>,
        __args: (RvalueRef<Option<Value<Noncopy>>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Option<Value<Noncopy>>>();
            (__p.clone()).write(
                ((args.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(Option::take),
            );
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = made_0.with(|_| ());
    let _ = visits_1.with(|_| ());
    let _ = temporary_calls_4.with(|_| ());
    let _ = global_values_7.with(|_| ());
    let _ = global_key_8.with(|_| ());
    let _ = conditional_key_9.with(|_| ());
    let _ = owned_key_10.with(|_| ());
    let _ = global_a_11.with(|_| ());
    let _ = global_b_12.with(|_| ());
    let _ = global_choose_13.with(|_| ());
    let _ = global_temporary_14.with(|_| ());
    let _ = global_conditional_15.with(|_| ());
    let _ = global_owned_16.with(|_| ());
}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub fn bar_1(x: LvalueRef<u32>) {
    let x = x.as_pointer();
    x.write((x.read()).wrapping_add(1_u32));
}
pub fn inc_2(x: LvalueRef<i32>) {
    let x = x.as_pointer();
    x.with_mut(|__v| __v.postfix_inc());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        { Point { x: 0, y: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, (Map<i16, (Value<i16>, Value<u32>)>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_0: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new(0_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_0.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(1_u32)
    };
    {
        temporary!(__tmp_1: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_1 = Rc::new(RefCell::new(1_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_1.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(2_u32)
    };
    {
        temporary!(__tmp_2: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2 = Rc::new(RefCell::new(2_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_2.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(3_u32)
    };
    assert!(
        ((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    {
        temporary!(__tmp_3: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_3 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_3.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 1_u32)
        )
    };
    {
        temporary!(__tmp_4: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(1_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_4.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 2_u32)
        )
    };
    {
        temporary!(__tmp_5: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(2_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_5.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 3_u32)
        )
    };
    let mut x: i32 = 4;
    {
        temporary!(__tmp_6: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new(1_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_6.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write((x as u32))
    };
    assert!(
        ((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    {
        temporary!(__tmp_7: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_7 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_7.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 1_u32)
        )
    };
    {
        temporary!(__tmp_8: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_8 = Rc::new(RefCell::new(1_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_8.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    {
        temporary!(__tmp_9: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_9 = Rc::new(RefCell::new(2_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_9.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 3_u32)
        )
    };
    {
        temporary!(__tmp_10: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0({
                temporary!(__tmp_10 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_10.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            })
        })
    };
    {
        temporary!(__tmp_11: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_11 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_11.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 1_u32)
        )
    };
    {
        temporary!(__tmp_12: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_1(LvalueRef::bind(
                ({
                    temporary!(__tmp_12 = Rc::new(RefCell::new(2_i16)));
                    ({
                        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_12.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                    })
                    .as_pointer()
                }),
            ))
        })
    };
    {
        temporary!(__tmp_13: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_13 = Rc::new(RefCell::new(2_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_13.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    {
        temporary!(__tmp_14: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ({
            temporary!(__tmp_14 = Rc::new(RefCell::new(0_i16)));
            (({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_14.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
            .read())
        })
        .wrapping_add({
            temporary!(__tmp_15 = Rc::new(RefCell::new(2_i16)));
            (({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_15.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
            .read())
        });
        {
            temporary!(__tmp_16 = Rc::new(RefCell::new(0_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_16.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(__rhs)
    };
    {
        temporary!(__tmp_17: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_17 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_17.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 5_u32)
        )
    };
    object!(
        end,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |end| (end.clone()).write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
    );
    object!(
        it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |it| (it.clone()).write(Map::find(
            (m.as_pointer()).bind_lvalue().as_pointer(),
            &((Rc::new(RefCell::new(1_i16))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
        ))
    );
    object!(
        const_it,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it| {
            temporary!(__tmp_18: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (const_it.clone()),
                ((temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(10_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    let mut x1: u32 = {
        temporary!(__tmp_19: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (end.as_pointer()).bind_lvalue_const(),
        ) {
            0_u32
        } else {
            (((temporary!(
                __tmp_19,
                (__tmp_19.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
        }
    };
    assert!((x1 == 4_u32));
    let mut x2: u32 = {
        temporary!(__tmp_21: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_20: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_20,
                    Constructor::construct(
                        (__tmp_20.as_pointer()),
                        ((end.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (((temporary!(
                __tmp_21,
                (__tmp_21.as_pointer()).write(
                    Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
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
        }
    };
    assert!((x2 == 0_u32));
    let mut x3: u32 = {
        temporary!(__tmp_23: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_22: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_22,
                    (__tmp_22.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (((temporary!(
                __tmp_23,
                (__tmp_23.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
        }
    };
    assert!((x3 == 4_u32));
    let mut x4: u32 = {
        temporary!(__tmp_26: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_25: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_24,
                    Constructor::construct(
                        (__tmp_24.as_pointer()),
                        ((temporary!(
                            __tmp_25,
                            (__tmp_25.as_pointer())
                                .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (((temporary!(
                __tmp_26,
                (__tmp_26.as_pointer()).write(
                    Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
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
        }
    };
    assert!((x4 == 0_u32));
    {
        temporary!(__tmp_27: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_27 = Rc::new(RefCell::new(4_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_27.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(5_u32)
    };
    object!(
        it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |it4| (it4.clone()).write(Map::find(
            (m.as_pointer()).bind_lvalue().as_pointer(),
            &((Rc::new(RefCell::new(4_i16))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
        ))
    );
    let mut p: Ptr<u32> = {
        temporary!(__tmp_28: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (((temporary!(
            __tmp_28,
            (__tmp_28.as_pointer()).write(
                Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p| __p.1.as_pointer())
        .bind_lvalue_const())
        .as_pointer())
    };
    let mut x5: u32 = (p.read());
    {
        temporary!(__tmp_29: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_29 = Rc::new(RefCell::new(4_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_29.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 5_u32)
        )
    };
    {
        temporary!(__tmp_30: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_30,
                (__tmp_30.as_pointer()).write(
                    Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 5_u32)
        )
    };
    assert!(((p.read()) == 5_u32));
    assert!((x5 == 5_u32));
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        temporary!(__tmp_31: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_31 = Rc::new(RefCell::new(4_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_31.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 6_u32)
        )
    };
    {
        temporary!(__tmp_32: Value<Ptr< (Value<i16>, Value<u32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_32,
                (__tmp_32.as_pointer()).write(
                    Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 6_u32)
        )
    };
    assert!(((p.read()) == 6_u32));
    assert!((x5 == 5_u32));
    object!(
        const_it4,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |const_it4| {
            temporary!(__tmp_33: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (const_it4.clone()),
                ((temporary!(
                    __tmp_33,
                    (__tmp_33.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(4_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    assert!(
        (((((Indirection::indirection((const_it4.as_pointer()).bind_lvalue_const()))
            .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p| __p.1.as_pointer())
        .bind_lvalue_const())
        .as_pointer()
        .read())
            == 6_u32)
    );
    let r: Ptr<Map<i16, (Value<i16>, Value<u32>)>> = m.as_pointer();
    assert!(
        (((r).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 4_usize)
    );
    {
        temporary!(__tmp_34: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_34,
                    (__tmp_34.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(4_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_35,
                    (__tmp_35.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_36: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<BidirectionalIterator<(Value<i16>, Value<u32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(Map::erase(
                ((r).clone()).bind_lvalue().as_pointer(),
                (temporary!(
                    __tmp_36,
                    Constructor::construct(
                        (__tmp_36.as_pointer()),
                        ((it4.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((r).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    {
        temporary!(__tmp_37: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_37,
                    (__tmp_37.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(4_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_38,
                    (__tmp_38.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_39: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_39 = Rc::new(RefCell::new(7_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_39.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_40: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_40 = Rc::new(RefCell::new(8_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_40.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_41: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_41 = Rc::new(RefCell::new(9_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_41.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(9_u32)
    };
    assert!(
        (((r).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 6_usize)
    );
    assert!(
        (Map::erase_key(
            (m.as_pointer()).bind_lvalue().as_pointer(),
            &((Rc::new(RefCell::new(10_i16))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
        ) == 0_usize)
    );
    let mut key9: i32 = 9;
    assert!(
        (Map::erase_key(
            (m.as_pointer()).bind_lvalue().as_pointer(),
            &((Rc::new(RefCell::new((key9 as i16)))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
        ) == 1_usize)
    );
    assert!(
        (((r).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 5_usize)
    );
    object!(
        cit,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |cit| {
            temporary!(__tmp_42: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (cit.clone()),
                ((temporary!(
                    __tmp_42,
                    (__tmp_42.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(7_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    object!(
        next,
        (BidirectionalIterator<(Value<i16>, Value<u32>)>),
        |next| {
            temporary!(__tmp_43: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (next.clone()).write(Map::erase(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                (temporary!(
                    __tmp_43,
                    Constructor::construct(
                        (__tmp_43.as_pointer()),
                        ((cit.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ))
        }
    );
    {
        temporary!(__tmp_44: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_44,
                    (__tmp_44.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(8_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_46: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_45,
                (__tmp_45.as_pointer()).write(Map::erase(
                    (m.as_pointer()).bind_lvalue().as_pointer(),
                    (temporary!(
                        __tmp_46,
                        Constructor::construct(
                            (__tmp_46.as_pointer()),
                            ((next.as_pointer()).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                ))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_47: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_47,
                    (__tmp_47.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(
        (((r).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    {
        temporary!(__tmp_48: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<BidirectionalIterator<(Value<i16>, Value<u32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_48,
                    (__tmp_48.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(8_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_49,
                    (__tmp_49.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        other_map,
        (Map<(Value<i32>, Value<i64>), (Value<(Value<i32>, Value<i64>)>, Value<f64>)>),
        |other_map| (other_map.clone()).write(Map::new())
    );
    assert!(
        ((other_map.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 0_usize)
    );
    object!(key0, ((Value<i32>, Value<i64>)), |key0| (key0.clone())
        .write((
            new_object::<i32, _, _>(((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue()),
            new_object::<i64, _, _>(((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue()),
        )));
    let mut value: f64 = 2_f64;
    ({
        let __map = (other_map.as_pointer()).bind_lvalue().as_pointer();
        let __key = (key0.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_f64))
    })
    .as_pointer()
    .write(value);
    value = ({
        let __map = (other_map.as_pointer()).bind_lvalue().as_pointer();
        let __key = (key0.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_f64))
    }
    .read());
    assert!(
        ((other_map.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 1_usize)
    );
    assert!(
        (({
            let __map = (other_map.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key0.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || 0_f64))
        }
        .read())
            == value)
    );
    assert!(
        ((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    let mut k: i32 = 0;
    {
        temporary!(__tmp_50: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_50 = Rc::new(RefCell::new((k as i16))));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_50.as_pointer()).bind_lvalue_const().as_pointer();
                    __map
                        .with(|__m| __m.get(&__key))
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                        .bind_lvalue()
                })
                .as_pointer()
                .read())
            } == 5_u32)
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_51: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_51 = Rc::new(RefCell::new((k as i16))));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_51.as_pointer()).bind_lvalue_const().as_pointer();
                    __map
                        .with(|__m| __m.get(&__key))
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                        .bind_lvalue()
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_52: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_52 = Rc::new(RefCell::new((k as i16))));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_52.as_pointer()).bind_lvalue_const().as_pointer();
                    __map
                        .with(|__m| __m.get(&__key))
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                        .bind_lvalue()
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    object!(m2, (Map<i32, (Value<i32>, Value<bool>)>), |m2| (m2.clone())
        .write(Map::new()));
    assert!(
        ((m2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 0_usize)
    );
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes.clone()),
        ()
    ));
    {
        let mut i: u32 = 60_u32;
        'loop_: while (i > 30_u32) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (indexes.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((i as i32)))).as_pointer()).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while (i > 60_u32) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (indexes.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((i as i32)))).as_pointer()).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while (i > 0_u32) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (indexes.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((i as i32)))).as_pointer()).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((indexes.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                ({
                    let __map = (m2.as_pointer()).bind_lvalue().as_pointer();
                    let __key =
                        ((CxxVector::element((indexes.as_pointer()).bind_lvalue(), (i as usize)))
                            .as_pointer())
                        .bind_lvalue_const()
                        .as_pointer();
                    __map.with_mut(|__m| __m.subscript(__key, || false))
                })
                .as_pointer()
                .write(((i).wrapping_rem(2_u32) != 0));
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((m2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == CxxVector::size((indexes.as_pointer()).bind_lvalue_const()))
    );
    let mut last: i32 = -1_i32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<bool>)>),
            |__begin1| (__begin1.clone())
                .write(Map::begin((m2.as_pointer()).bind_lvalue().as_pointer()))
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<bool>)>),
            |__end1| (__end1.clone()).write(Map::end((m2.as_pointer()).bind_lvalue().as_pointer()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let pair: Ptr<(Value<i32>, Value<bool>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(
                ({
                    ((((pair).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p| __p.0.as_pointer())
                        .bind_lvalue_const())
                    .as_pointer()
                    .read())
                } > { last })
            );
            assert!(
                ({
                    (((((pair).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p| __p.1.as_pointer())
                        .bind_lvalue_const())
                    .as_pointer()
                    .read()) as i32)
                } == {
                    (((((pair).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p| __p.0.as_pointer())
                        .bind_lvalue_const())
                    .as_pointer()
                    .read())
                        % 2)
                })
            );
            last = ((((pair).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
            .as_pointer()
            .read());
        }
    }
    object!(m3, (Map<i32, (Value<i32>, Value<i32>)>), |m3| (m3.clone())
        .write(Map::new()));
    object!(
        inserted,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |inserted| {
            temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<i32>),
                    CxxAllocator<(Value<i32>, Value<i32>)>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(1)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(2)))),
                ));
                let (__it, __inserted) = Map::emplace(
                    (m3.as_pointer()).bind_lvalue().as_pointer(),
                    &__entry.0.as_pointer(),
                    || __entry,
                );
                (inserted.clone()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            }
        }
    );
    assert!(
        ((((inserted.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read()) as bool)
    );
    {
        temporary!(__tmp_55: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_55,
                (__tmp_55.as_pointer()).write(
                    Indirection::indirection(
                        (((inserted.as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p| __p.0.as_pointer())
                            .bind_lvalue_const())
                        .as_pointer())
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
                == 2)
        )
    };
    object!(
        not_inserted,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |not_inserted| {
            temporary!(__tmp_56: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<i32>),
                    CxxAllocator<(Value<i32>, Value<i32>)>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(1)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(3)))),
                ));
                let (__it, __inserted) = Map::emplace(
                    (m3.as_pointer()).bind_lvalue().as_pointer(),
                    &__entry.0.as_pointer(),
                    || __entry,
                );
                (not_inserted.clone()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            }
        }
    );
    assert!(
        (!(((not_inserted.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read()))
    );
    {
        temporary!(__tmp_58: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_58,
                (__tmp_58.as_pointer()).write(
                    Indirection::indirection(
                        (((not_inserted.as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p| __p.0.as_pointer())
                            .bind_lvalue_const())
                        .as_pointer())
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
                == 2)
        )
    };
    {
        temporary!(__tmp_59: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<i32>),
                    CxxAllocator<(Value<i32>, Value<i32>)>,
                    _,
                    _,
                >((<RvalueRef<(Value<i32>, Value<i32>)>>::bind(
                    temporary!(
                        __tmp_59,
                        (__tmp_59.as_pointer()).write((
                            Rc::new(RefCell::new(move_constructed(
                                &((Rc::new(RefCell::new(4))).as_pointer())
                                    .bind_rvalue()
                                    .as_pointer()
                            ))),
                            Rc::new(RefCell::new(move_constructed(
                                &((Rc::new(RefCell::new(5))).as_pointer())
                                    .bind_rvalue()
                                    .as_pointer()
                            ))),
                        ))
                    ),
                ),));
                let (__it, __inserted) = Map::emplace(
                    (m3.as_pointer()).bind_lvalue().as_pointer(),
                    &__entry.0.as_pointer(),
                    || __entry,
                );
                (__v.as_pointer()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            };
        }
    };
    assert!(
        ((m3.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 2_usize)
    );
    {
        temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_60 = Rc::new(RefCell::new(1)));
                (({
                    let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_60.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 2)
        )
    };
    {
        temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_61 = Rc::new(RefCell::new(4)));
                (({
                    let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_61.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 5)
        )
    };
    object!(
        hinted,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |hinted| {
            temporary!(__tmp_63: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let _ = (temporary!(
                    __tmp_62,
                    Constructor::construct(
                        (__tmp_62.as_pointer()),
                        ((temporary!(
                            __tmp_63,
                            (__tmp_63.as_pointer())
                                .write(Map::end((m3.as_pointer()).bind_lvalue().as_pointer()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<i32>),
                    CxxAllocator<(Value<i32>, Value<i32>)>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(6)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(7)))),
                ));
                (hinted.clone()).write(
                    Map::emplace(
                        (m3.as_pointer()).bind_lvalue().as_pointer(),
                        &__entry.0.as_pointer(),
                        || __entry,
                    )
                    .0,
                )
            }
        }
    );
    {
        temporary!(__tmp_66: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_66,
                (__tmp_66.as_pointer()).write(
                    Indirection::indirection((hinted.as_pointer()).bind_lvalue_const())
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
                == 7)
        )
    };
    let key1: Value<i32> = Rc::new(RefCell::new(1));
    object!(
        tried,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |tried| {
            let __args = 9;
            let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key1.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || {
                (
                    Rc::new(RefCell::new(copy_constructed(__key.clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            });
            (tried.clone()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        }
    );
    assert!(
        (!(((tried.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read()))
    );
    {
        temporary!(__tmp_67: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_67,
                (__tmp_67.as_pointer()).write(
                    Indirection::indirection(
                        (((tried.as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p| __p.0.as_pointer())
                            .bind_lvalue_const())
                        .as_pointer())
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
                == 2)
        )
    };
    let key8: Value<i32> = Rc::new(RefCell::new(8));
    object!(
        tried_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                Value<bool>
            )
        ),
        |tried_new| {
            let __args = 9;
            let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key8.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || {
                (
                    Rc::new(RefCell::new(copy_constructed(__key.clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            });
            (tried_new.clone()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        }
    );
    assert!(
        ((((tried_new.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read()) as bool)
    );
    {
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_68 = Rc::new(RefCell::new(8)));
                (({
                    let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_68.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 9)
        )
    };
    assert!(
        ((m3.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 4_usize)
    );
    object!(points, (Map<i32, (Value<i32>, Value<Point>)>), |points| {
        (points.clone()).write(Map::new())
    });
    object!(
        point_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
                Value<bool>
            )
        ),
        |point_new| {
            let __args = {
                let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Point::constructor_2(__v.as_pointer(), 3, 4);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            let __map = (points.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key1.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || {
                (
                    Rc::new(RefCell::new(copy_constructed(__key.clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Point,
                        CxxAllocator<(Value<i32>, Value<Point>)>,
                        _,
                        _,
                    >(__args))),
                )
            });
            (point_new.clone()).write((
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            ))
        }
    );
    assert!(
        ((((point_new.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read()) as bool)
    );
    {
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_69 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_69.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Point>::default_constructed())
                    })
                })
                .as_pointer()
                .with(|__s| __s.x)
            } == 3)
        )
    };
    {
        temporary!(__tmp_70: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_70 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_70.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Point>::default_constructed())
                    })
                })
                .as_pointer()
                .with(|__s| __s.y)
            } == 4)
        )
    };
    {
        temporary!(__tmp_71: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Point>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __entry = map_emplace_constructed::<
                    (Value<i32>, Value<Point>),
                    CxxAllocator<(Value<i32>, Value<Point>)>,
                    _,
                    _,
                >((
                    <LvalueRef<i32>>::bind(key8.as_pointer()),
                    <RvalueRef<Point>>::bind(temporary!(
                        __tmp_71,
                        Point::constructor_2(__tmp_71.as_pointer(), 5, 6)
                    )),
                ));
                let (__it, __inserted) = Map::emplace(
                    (points.as_pointer()).bind_lvalue().as_pointer(),
                    &__entry.0.as_pointer(),
                    || __entry,
                );
                (__v.as_pointer()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            };
        }
    };
    {
        temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_72 = Rc::new(RefCell::new(8)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_72.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Point>::default_constructed())
                    })
                })
                .as_pointer()
                .with(|__s| __s.x)
            } == 5)
        )
    };
    {
        temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_73 = Rc::new(RefCell::new(8)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_73.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| {
                        __m.subscript_move(__key, || <Point>::default_constructed())
                    })
                })
                .as_pointer()
                .with(|__s| __s.y)
            } == 6)
        )
    };
    assert!(
        ((points.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 2_usize)
    );
    object!(
        mi,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |mi| (mi.clone()).write(Map::begin((m3.as_pointer()).bind_lvalue().as_pointer()))
    );
    let mr: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        (PrefixIncrement::prefix_increment((mi.as_pointer()).bind_lvalue())).as_pointer();
    {
        temporary!(__tmp_74: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (mr).clone() } == { (mi.as_pointer()) })
                && ((((temporary!(
                    __tmp_74,
                    (__tmp_74.as_pointer()).write(
                        Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
                .as_pointer()
                .read())
                    == 4))
        )
    };
    let md: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
        (PrefixDecrement::prefix_decrement((mi.as_pointer()).bind_lvalue())).as_pointer();
    {
        temporary!(__tmp_75: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (md).clone() } == { (mi.as_pointer()) })
                && ((((temporary!(
                    __tmp_75,
                    (__tmp_75.as_pointer()).write(
                        Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
                .as_pointer()
                .read())
                    == 1))
        )
    };
    k = 0;
    let value_0: Ptr<u32> = {
        temporary!(__tmp_76: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_76 = Rc::new(RefCell::new((k as i16))));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_76.as_pointer()).bind_lvalue_const().as_pointer();
                __map
                    .with(|__m| __m.get(&__key))
                    .expect("out of range!")
                    .borrow()
                    .1
                    .as_pointer()
                    .bind_lvalue()
            })
            .as_pointer()
        })
    };
    assert!(
        ((((((((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len()))
        .wrapping_add((x1 as usize)))
        .wrapping_add((x2 as usize)))
        .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((value_0.read()) as usize))
            == 21_usize)
    );
    let pk1: Value<i32> = Rc::new(RefCell::new(0));
    let pk2: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        ptr_counts,
        (Map<Ptr<i32>, (Value<Ptr<i32>>, Value<i32>)>),
        |ptr_counts| (ptr_counts.clone()).write(Map::new())
    );
    let ptr_key: Value<Ptr<i32>> = Rc::new(RefCell::new((pk1.as_pointer())));
    ({
        let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
        let __key = (ptr_key.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(1);
    (*ptr_key.borrow_mut()) = (pk2.as_pointer());
    ({
        let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
        let __key = (ptr_key.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(2);
    {
        ({
            let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
            let __key = (ptr_key.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
        })
        .as_pointer()
        .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(
        ((ptr_counts.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 2_usize)
    );
    assert!(
        (({
            let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
            let __key = (ptr_key.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
        }
        .read())
            == 5)
    );
    (*ptr_key.borrow_mut()) = (pk1.as_pointer());
    assert!(
        (({
            let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
            let __key = (ptr_key.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
        }
        .read())
            == 1)
    );
    {
        temporary!(__tmp_77: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                temporary!(__tmp_77 = Rc::new(RefCell::new((pk2.as_pointer()))));
                ({
                    let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_77.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    {
        temporary!(__tmp_78: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_78 = Rc::new(RefCell::new((pk2.as_pointer()))));
                (({
                    let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_78.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 6)
        )
    };
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        object!(t, (Map<i64, (Value<i64>, Value<i32>)>), |t| (t.clone())
            .write(Map::new()));
        {
            temporary!(__tmp_79: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_79 = Rc::new(RefCell::new(1_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_79.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            }
            .write(5)
        };
        {
            temporary!(__tmp_80: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                {
                    temporary!(__tmp_80 = Rc::new(RefCell::new(2_i64)));
                    ({
                        let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_80.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_81: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_81 = Rc::new(RefCell::new(3_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_81.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_82: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_82 = Rc::new(RefCell::new(1_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_82.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            })
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_83: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_83 = Rc::new(RefCell::new(2_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_83.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            })
        };
        p.write(4);
        {
            temporary!(__tmp_84: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_2(LvalueRef::bind(
                    ({
                        temporary!(__tmp_84 = Rc::new(RefCell::new(3_i64)));
                        ({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_84.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                    }),
                ))
            })
        };
        {
            temporary!(__tmp_85: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            swap(
                ({
                    temporary!(__tmp_85 = Rc::new(RefCell::new(1_i64)));
                    ({
                        let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_85.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                })
                .bind_lvalue(),
                ({
                    temporary!(__tmp_86 = Rc::new(RefCell::new(2_i64)));
                    ({
                        let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_86.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                })
                .bind_lvalue(),
            )
        };
        let mut x: i32 = {
            temporary!(__tmp_87: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_87 = Rc::new(RefCell::new(1_i64)));
                (({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_87.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } + {
                temporary!(__tmp_88 = Rc::new(RefCell::new(2_i64)));
                (({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_88.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            })
        };
        {
            temporary!(__tmp_89: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_91: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            assert!(
                ((((x == 10)
                    && ({
                        temporary!(__tmp_89 = Rc::new(RefCell::new(1_i64)));
                        (({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_89.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                        .read())
                    } == 4))
                    && ({
                        temporary!(__tmp_90 = Rc::new(RefCell::new(2_i64)));
                        (({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_90.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                        .read())
                    } == 6))
                    && ({
                        temporary!(__tmp_91 = Rc::new(RefCell::new(3_i64)));
                        (({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_91.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                        .read())
                    } == 2))
            )
        };
    }
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<(Value<i32>, Value<i32>)>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
            (__p.clone()).write((
                new_object::<i32, _, _>(((args_2).clone()).bind_rvalue()),
                new_object::<i32, _, _>(((args_3).clone()).bind_rvalue()),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (RvalueRef<(Value<i32>, Value<i32>)>,),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<(Value<i32>, Value<i32>)>,
        __args: (RvalueRef<(Value<i32>, Value<i32>)>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
            Constructor::construct((__p.clone()), (((args).clone()).bind_rvalue(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Point>)>,
        (LvalueRef<i32>, RvalueRef<Point>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<Point>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Point>)>>,
        p: Ptr<(Value<i32>, Value<Point>)>,
        __args: (LvalueRef<i32>, RvalueRef<Point>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Point>)>();
            (__p.clone()).write((
                new_object::<i32, _, _>(((args_2).clone()).bind_lvalue()),
                new_object::<Point, _, _>(((args_3).clone()).bind_rvalue()),
            ));
            __p
        });
    }
}
impl Constructor<()> for Point {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl ConstructibleFrom<(Self,)> for Point {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(args.read());
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}

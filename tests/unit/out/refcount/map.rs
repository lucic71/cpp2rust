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
    x.write((x.read()).wrapping_add(1_u32));
}
pub fn inc_2(x: LvalueRef<i32>) {
    x.with_mut(|__v| __v.postfix_inc());
}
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
pub fn map_scalar_keys_3() {
    object!(m, (Map<i32, CxxPair<i32, i32>>), |m| (m.clone())
        .write(Map::new()));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 5) {
            'for_body: {
                let __rhs = ((*i.borrow()) * (*i.borrow()));
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (i.as_pointer()).bind_lvalue_const().as_pointer();
                    __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                })
                .as_pointer()
                .write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    let key: Value<i32> = Rc::new(RefCell::new(3));
    {
        temporary!(__tmp_1: Value<BidirectionalIterator<CxxPair<i32, i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
            }
            .read())
                == 9)
                && (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
                    field_ptr!(
                        __map.with(|__m| __m.get(&__key)).expect("out of range!"),
                        second
                    )
                    .bind_lvalue()
                }
                .read())
                    == 9))
                && ((temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write(
                        Indirection::indirection(
                            (temporary!(
                                __tmp_1,
                                (__tmp_1.as_pointer()).write(Map::find(
                                    (m.as_pointer()).bind_lvalue().as_pointer(),
                                    &(key.as_pointer()).bind_lvalue_const().as_pointer()
                                ))
                            ))
                            .bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.second)
                    == 9))
        )
    };
    {
        temporary!(__tmp_2: Value<BidirectionalIterator<CxxPair<i32, i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<BidirectionalIterator<CxxPair<i32, i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Map::erase_key(
                (m.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()).bind_lvalue_const().as_pointer()
            ) == 1_usize)
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_2,
                        (__tmp_2.as_pointer()).write(Map::find(
                            (m.as_pointer()).bind_lvalue().as_pointer(),
                            &(key.as_pointer()).bind_lvalue_const().as_pointer()
                        ))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_3,
                        (__tmp_3.as_pointer())
                            .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                    ))
                    .bind_lvalue_const()
                )))
        )
    };
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            let __map = (m.as_pointer()).bind_lvalue().as_pointer();
            let __key = ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(2)));
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_4.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            })
            .bind_lvalue_const()
            .as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
        })
        .as_pointer()
        .write(77)
    };
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (key.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .with_mut(|__v| __v.postfix_inc());
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_5 = Rc::new(RefCell::new(4)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_5.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 77)
                && ({
                    temporary!(__tmp_6 = Rc::new(RefCell::new(3)));
                    (({
                        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_6.as_pointer()).bind_lvalue_const().as_pointer();
                        field_ptr!(
                            __map.with(|__m| __m.get(&__key)).expect("out of range!"),
                            second
                        )
                        .bind_lvalue()
                    })
                    .as_pointer()
                    .read())
                } == 1))
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, (Map<i16, CxxPair<i16, u32>>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_7: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_7 = Rc::new(RefCell::new(0_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_7.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(1_u32)
    };
    {
        temporary!(__tmp_8: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(1_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_8.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(2_u32)
    };
    {
        temporary!(__tmp_9: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_9 = Rc::new(RefCell::new(2_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_9.as_pointer()).bind_rvalue().as_pointer();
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
        temporary!(__tmp_10: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_10 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_10.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 1_u32)
        )
    };
    {
        temporary!(__tmp_11: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_11 = Rc::new(RefCell::new(1_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_11.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 2_u32)
        )
    };
    {
        temporary!(__tmp_12: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_12 = Rc::new(RefCell::new(2_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_12.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 3_u32)
        )
    };
    let mut x: i32 = 4;
    {
        temporary!(__tmp_13: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13 = Rc::new(RefCell::new(1_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_13.as_pointer()).bind_rvalue().as_pointer();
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
        temporary!(__tmp_14: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_14 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_14.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 1_u32)
        )
    };
    {
        temporary!(__tmp_15: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_15 = Rc::new(RefCell::new(1_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_15.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    {
        temporary!(__tmp_16: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_16 = Rc::new(RefCell::new(2_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_16.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 3_u32)
        )
    };
    {
        temporary!(__tmp_17: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0({
                temporary!(__tmp_17 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_17.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            })
        })
    };
    {
        temporary!(__tmp_18: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_18 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_18.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 1_u32)
        )
    };
    {
        temporary!(__tmp_19: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_1(
                ({
                    temporary!(__tmp_19 = Rc::new(RefCell::new(2_i16)));
                    ({
                        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_19.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                    })
                    .as_pointer()
                })
                .bind_lvalue(),
            )
        })
    };
    {
        temporary!(__tmp_20: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_20 = Rc::new(RefCell::new(2_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_20.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    {
        temporary!(__tmp_21: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ({
            temporary!(__tmp_21 = Rc::new(RefCell::new(0_i16)));
            (({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_21.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
            .read())
        })
        .wrapping_add({
            temporary!(__tmp_22 = Rc::new(RefCell::new(2_i16)));
            (({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_22.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
            .read())
        });
        {
            temporary!(__tmp_23 = Rc::new(RefCell::new(0_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_23.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(__rhs)
    };
    {
        temporary!(__tmp_24: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_24 = Rc::new(RefCell::new(0_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_24.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 5_u32)
        )
    };
    object!(end, (BidirectionalIterator<CxxPair<i16, u32>>), |end| (end
        .clone())
    .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer())));
    object!(it, (BidirectionalIterator<CxxPair<i16, u32>>), |it| (it
        .clone())
    .write(Map::find(
        (m.as_pointer()).bind_lvalue().as_pointer(),
        &((Rc::new(RefCell::new(1_i16))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
    )));
    object!(
        const_it,
        (BidirectionalIterator<CxxPair<i16, u32>>),
        |const_it| {
            temporary!(__tmp_25: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (const_it.clone()),
                ((temporary!(
                    __tmp_25,
                    (__tmp_25.as_pointer()).write(Map::find(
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
        temporary!(__tmp_26: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (end.as_pointer()).bind_lvalue_const(),
        ) {
            0_u32
        } else {
            (temporary!(
                __tmp_26,
                (__tmp_26.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
        }
    };
    assert!((x1 == 4_u32));
    let mut x2: u32 = {
        temporary!(__tmp_28: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_27: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_27,
                    Constructor::construct(
                        (__tmp_27.as_pointer()),
                        ((end.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (temporary!(
                __tmp_28,
                (__tmp_28.as_pointer()).write(
                    Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
        }
    };
    assert!((x2 == 0_u32));
    let mut x3: u32 = {
        temporary!(__tmp_30: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_29: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_29,
                    (__tmp_29.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (temporary!(
                __tmp_30,
                (__tmp_30.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
        }
    };
    assert!((x3 == 4_u32));
    let mut x4: u32 = {
        temporary!(__tmp_33: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if {
            temporary!(__tmp_32: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_31: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal(
                (const_it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_31,
                    Constructor::construct(
                        (__tmp_31.as_pointer()),
                        ((temporary!(
                            __tmp_32,
                            (__tmp_32.as_pointer())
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
            (temporary!(
                __tmp_33,
                (__tmp_33.as_pointer()).write(
                    Indirection::indirection((const_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
        }
    };
    assert!((x4 == 0_u32));
    {
        temporary!(__tmp_34: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_34 = Rc::new(RefCell::new(4_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_34.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(5_u32)
    };
    object!(it4, (BidirectionalIterator<CxxPair<i16, u32>>), |it4| (it4
        .clone())
    .write(Map::find(
        (m.as_pointer()).bind_lvalue().as_pointer(),
        &((Rc::new(RefCell::new(4_i16))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
    )));
    let mut p: Ptr<u32> = {
        temporary!(__tmp_35: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (field_ptr!(
            (temporary!(
                __tmp_35,
                (__tmp_35.as_pointer()).write(
                    Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read()),
            second
        ))
    };
    let mut x5: u32 = (p.read());
    {
        temporary!(__tmp_36: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_36 = Rc::new(RefCell::new(4_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_36.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 5_u32)
        )
    };
    {
        temporary!(__tmp_37: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_37,
                (__tmp_37.as_pointer()).write(
                    Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
                == 5_u32)
        )
    };
    assert!(((p.read()) == 5_u32));
    assert!((x5 == 5_u32));
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        temporary!(__tmp_38: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_38 = Rc::new(RefCell::new(4_i16)));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_38.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
                })
                .as_pointer()
                .read())
            } == 6_u32)
        )
    };
    {
        temporary!(__tmp_39: Value<Ptr< CxxPair<i16, u32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_39,
                (__tmp_39.as_pointer()).write(
                    Indirection::indirection((it4.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
                == 6_u32)
        )
    };
    assert!(((p.read()) == 6_u32));
    assert!((x5 == 5_u32));
    object!(
        const_it4,
        (BidirectionalIterator<CxxPair<i16, u32>>),
        |const_it4| {
            temporary!(__tmp_40: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (const_it4.clone()),
                ((temporary!(
                    __tmp_40,
                    (__tmp_40.as_pointer()).write(Map::find(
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
        ((Indirection::indirection((const_it4.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .with(|__s| (__s).second)
            == 6_u32)
    );
    let r: LvalueRef<Map<i16, CxxPair<i16, u32>>> =
        <LvalueRef<Map<i16, CxxPair<i16, u32>>>>::bind(m.as_pointer());
    assert!(
        (((r.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 4_usize)
    );
    {
        temporary!(__tmp_41: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_41,
                    (__tmp_41.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(4_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_42,
                    (__tmp_42.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_43: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<BidirectionalIterator<CxxPair<i16, u32>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(Map::erase(
                ((r.as_pointer()).clone()).bind_lvalue().as_pointer(),
                (temporary!(
                    __tmp_43,
                    Constructor::construct(
                        (__tmp_43.as_pointer()),
                        ((it4.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((r.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    {
        temporary!(__tmp_44: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_44,
                    (__tmp_44.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(4_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_45,
                    (__tmp_45.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_46: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_46 = Rc::new(RefCell::new(7_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_46.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(7_u32)
    };
    {
        temporary!(__tmp_47: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_47 = Rc::new(RefCell::new(8_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_47.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(8_u32)
    };
    {
        temporary!(__tmp_48: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_48 = Rc::new(RefCell::new(9_i16)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_48.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_u32))
            })
            .as_pointer()
        }
        .write(9_u32)
    };
    assert!(
        (((r.as_pointer()).clone())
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
        (((r.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 5_usize)
    );
    object!(cit, (BidirectionalIterator<CxxPair<i16, u32>>), |cit| {
        temporary!(__tmp_49: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (cit.clone()),
            ((temporary!(
                __tmp_49,
                (__tmp_49.as_pointer()).write(Map::find(
                    (m.as_pointer()).bind_lvalue().as_pointer(),
                    &((Rc::new(RefCell::new(7_i16))).as_pointer())
                        .bind_lvalue_const()
                        .as_pointer()
                ))
            ))
            .bind_lvalue_const(),),
        )
    });
    object!(next, (BidirectionalIterator<CxxPair<i16, u32>>), |next| {
        temporary!(__tmp_50: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (next.clone()).write(Map::erase(
            (m.as_pointer()).bind_lvalue().as_pointer(),
            (temporary!(
                __tmp_50,
                Constructor::construct(
                    (__tmp_50.as_pointer()),
                    ((cit.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        ))
    });
    {
        temporary!(__tmp_51: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_51,
                    (__tmp_51.as_pointer()).write(Map::find(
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
        temporary!(__tmp_53: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (next.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_52,
                (__tmp_52.as_pointer()).write(Map::erase(
                    (m.as_pointer()).bind_lvalue().as_pointer(),
                    (temporary!(
                        __tmp_53,
                        Constructor::construct(
                            (__tmp_53.as_pointer()),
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
        temporary!(__tmp_54: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_54,
                    (__tmp_54.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(
        (((r.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 3_usize)
    );
    {
        temporary!(__tmp_55: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<BidirectionalIterator<CxxPair<i16, u32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_55,
                    (__tmp_55.as_pointer()).write(Map::find(
                        (m.as_pointer()).bind_lvalue().as_pointer(),
                        &((Rc::new(RefCell::new(8_i16))).as_pointer())
                            .bind_lvalue_const()
                            .as_pointer()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_56,
                    (__tmp_56.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        other_map,
        (Map<CxxPair<i32, i64>, CxxPair<CxxPair<i32, i64>, f64>>),
        |other_map| (other_map.clone()).write(Map::new())
    );
    assert!(
        ((other_map.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == 0_usize)
    );
    object!(key0, (CxxPair<i32, i64>), |key0| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((key0.clone()), first), 1);
        <i64 as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((key0.clone()), second),
            (1 as i64),
        )
    });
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
        temporary!(__tmp_57: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_57 = Rc::new(RefCell::new((k as i16))));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_57.as_pointer()).bind_lvalue_const().as_pointer();
                    field_ptr!(
                        __map.with(|__m| __m.get(&__key)).expect("out of range!"),
                        second
                    )
                    .bind_lvalue()
                })
                .as_pointer()
                .read())
            } == 5_u32)
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_58: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_58 = Rc::new(RefCell::new((k as i16))));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_58.as_pointer()).bind_lvalue_const().as_pointer();
                    field_ptr!(
                        __map.with(|__m| __m.get(&__key)).expect("out of range!"),
                        second
                    )
                    .bind_lvalue()
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_59: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_59 = Rc::new(RefCell::new((k as i16))));
                (({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_59.as_pointer()).bind_lvalue_const().as_pointer();
                    field_ptr!(
                        __map.with(|__m| __m.get(&__key)).expect("out of range!"),
                        second
                    )
                    .bind_lvalue()
                })
                .as_pointer()
                .read())
            } == 4_u32)
        )
    };
    object!(m2, (Map<i32, CxxPair<i32, bool>>), |m2| (m2.clone())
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
            (BidirectionalIterator<CxxPair<i32, bool>>),
            |__begin1| (__begin1.clone())
                .write(Map::begin((m2.as_pointer()).bind_lvalue().as_pointer()))
        );
        object!(
            __end1,
            (BidirectionalIterator<CxxPair<i32, bool>>),
            |__end1| (__end1.clone()).write(Map::end((m2.as_pointer()).bind_lvalue().as_pointer()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let pair: LvalueRef<CxxPair<i32, bool>> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())).clone())
                    .bind_lvalue();
            assert!(({ pair.with(|__s| __s.first) } > { last }));
            assert!(
                ({ (pair.with(|__s| __s.second) as i32) } == { (pair.with(|__s| __s.first) % 2) })
            );
            last = pair.with(|__s| __s.first);
        }
    }
    object!(m3, (Map<i32, CxxPair<i32, i32>>), |m3| (m3.clone())
        .write(Map::new()));
    object!(
        inserted,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |inserted| {
            temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __entry = map_emplace_constructed::<
                    CxxPair<i32, i32>,
                    CxxAllocator<CxxPair<i32, i32>>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(1)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(2)))),
                ));
                let (__it, __inserted) =
                    Map::emplace_entry((m3.as_pointer()).bind_lvalue().as_pointer(), __entry);
                (inserted.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!(({ (*inserted.borrow()).second } as bool));
    {
        temporary!(__tmp_62: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_62,
                (__tmp_62.as_pointer()).write(
                    Indirection::indirection(
                        (field_ptr!(inserted.as_pointer(), first)).bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
                == 2)
        )
    };
    object!(
        not_inserted,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |not_inserted| {
            temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __entry = map_emplace_constructed::<
                    CxxPair<i32, i32>,
                    CxxAllocator<CxxPair<i32, i32>>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(1)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(3)))),
                ));
                let (__it, __inserted) =
                    Map::emplace_entry((m3.as_pointer()).bind_lvalue().as_pointer(), __entry);
                (not_inserted.clone()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            }
        }
    );
    assert!((!({ (*not_inserted.borrow()).second })));
    {
        temporary!(__tmp_65: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_65,
                (__tmp_65.as_pointer()).write(
                    Indirection::indirection(
                        (field_ptr!(not_inserted.as_pointer(), first)).bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
                == 2)
        )
    };
    {
        temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<CxxPair<i32, i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __entry =
                    map_emplace_constructed::<
                        CxxPair<i32, i32>,
                        CxxAllocator<CxxPair<i32, i32>>,
                        _,
                        _,
                    >((<RvalueRef<CxxPair<i32, i32>>>::bind(temporary!(
                        __tmp_66,
                        ({
                            temporary!(__tmp_67 = Rc::new(RefCell::new(4)));
                            temporary!(__tmp_68 = Rc::new(RefCell::new(5)));
                            (__tmp_66.as_pointer()).write(CxxPair {
                                first: move_constructed(
                                    &(__tmp_67.as_pointer()).bind_rvalue().as_pointer(),
                                ),
                                second: move_constructed(
                                    &(__tmp_68.as_pointer()).bind_rvalue().as_pointer(),
                                ),
                            })
                        })
                    )),));
                let (__it, __inserted) =
                    Map::emplace_entry((m3.as_pointer()).bind_lvalue().as_pointer(), __entry);
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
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
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_69 = Rc::new(RefCell::new(1)));
                (({
                    let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_69.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 2)
        )
    };
    {
        temporary!(__tmp_70: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_70 = Rc::new(RefCell::new(4)));
                (({
                    let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_70.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 5)
        )
    };
    object!(
        hinted,
        (BidirectionalIterator<CxxPair<i32, i32>>),
        |hinted| {
            temporary!(__tmp_72: Value<BidirectionalIterator<CxxPair<i32, i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_71: Value<BidirectionalIterator<CxxPair<i32, i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let _ = (temporary!(
                    __tmp_71,
                    Constructor::construct(
                        (__tmp_71.as_pointer()),
                        ((temporary!(
                            __tmp_72,
                            (__tmp_72.as_pointer())
                                .write(Map::end((m3.as_pointer()).bind_lvalue().as_pointer()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __entry = map_emplace_constructed::<
                    CxxPair<i32, i32>,
                    CxxAllocator<CxxPair<i32, i32>>,
                    _,
                    _,
                >((
                    <RvalueRef<i32>>::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(6)))),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(7)))),
                ));
                (hinted.clone()).write(
                    Map::emplace_entry((m3.as_pointer()).bind_lvalue().as_pointer(), __entry).0,
                )
            }
        }
    );
    {
        temporary!(__tmp_75: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_75,
                (__tmp_75.as_pointer()).write(
                    Indirection::indirection((hinted.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
                == 7)
        )
    };
    let key1: Value<i32> = Rc::new(RefCell::new(1));
    object!(
        tried,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |tried| {
            let __args = 9;
            let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key1.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                    __args,
                ),
            });
            (tried.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    assert!((!({ (*tried.borrow()).second })));
    {
        temporary!(__tmp_76: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_76,
                (__tmp_76.as_pointer()).write(
                    Indirection::indirection(
                        (field_ptr!(tried.as_pointer(), first)).bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .with(|__s| __s.second)
                == 2)
        )
    };
    let key8: Value<i32> = Rc::new(RefCell::new(8));
    object!(
        tried_new,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |tried_new| {
            let __args = 9;
            let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key8.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                    __args,
                ),
            });
            (tried_new.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    assert!(({ (*tried_new.borrow()).second } as bool));
    {
        temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_77 = Rc::new(RefCell::new(8)));
                (({
                    let __map = (m3.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_77.as_pointer()).bind_rvalue().as_pointer();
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
    object!(points, (Map<i32, CxxPair<i32, Point>>), |points| (points
        .clone())
    .write(Map::new()));
    object!(
        point_new,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Point>>, bool>),
        |point_new| {
            let __args = {
                let __v: Value<Point> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Point::constructor_2(__v.as_pointer(), 3, 4);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            let __map = (points.as_pointer()).bind_lvalue().as_pointer();
            let __key = (key1.as_pointer()).bind_lvalue_const().as_pointer();
            let (__it, __inserted) = Map::emplace(__map, &__key, || CxxPair {
                first: copy_constructed(__key.clone()),
                second: map_emplace_constructed::<Point, CxxAllocator<CxxPair<i32, Point>>, _, _>(
                    __args,
                ),
            });
            (point_new.clone()).write(CxxPair {
                first: __it,
                second: __inserted,
            })
        }
    );
    assert!(({ (*point_new.borrow()).second } as bool));
    {
        temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_78 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_78.as_pointer()).bind_rvalue().as_pointer();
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
        temporary!(__tmp_79: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_79 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_79.as_pointer()).bind_rvalue().as_pointer();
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
        temporary!(__tmp_80: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<CxxPair<BidirectionalIterator<CxxPair<i32, Point>>, bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __entry = map_emplace_constructed::<
                    CxxPair<i32, Point>,
                    CxxAllocator<CxxPair<i32, Point>>,
                    _,
                    _,
                >((
                    <LvalueRef<i32>>::bind(key8.as_pointer()),
                    <RvalueRef<Point>>::bind(temporary!(
                        __tmp_80,
                        Point::constructor_2(__tmp_80.as_pointer(), 5, 6)
                    )),
                ));
                let (__it, __inserted) =
                    Map::emplace_entry((points.as_pointer()).bind_lvalue().as_pointer(), __entry);
                (__v.as_pointer()).write(CxxPair {
                    first: __it,
                    second: __inserted,
                })
            };
        }
    };
    {
        temporary!(__tmp_81: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_81 = Rc::new(RefCell::new(8)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_81.as_pointer()).bind_rvalue().as_pointer();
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
        temporary!(__tmp_82: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_82 = Rc::new(RefCell::new(8)));
                ({
                    let __map = (points.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_82.as_pointer()).bind_rvalue().as_pointer();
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
    object!(mi, (BidirectionalIterator<CxxPair<i32, i32>>), |mi| (mi
        .clone())
    .write(Map::begin((m3.as_pointer()).bind_lvalue().as_pointer())));
    let mr: LvalueRef<BidirectionalIterator<CxxPair<i32, i32>>> =
        ((PrefixIncrement::prefix_increment((mi.as_pointer()).bind_lvalue())).clone())
            .bind_lvalue();
    {
        temporary!(__tmp_83: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (mr.as_pointer()).clone() } == { (mi.as_pointer()) })
                && ((temporary!(
                    __tmp_83,
                    (__tmp_83.as_pointer()).write(
                        Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.first)
                    == 4))
        )
    };
    let md: LvalueRef<BidirectionalIterator<CxxPair<i32, i32>>> =
        ((PrefixDecrement::prefix_decrement((mi.as_pointer()).bind_lvalue())).clone())
            .bind_lvalue();
    {
        temporary!(__tmp_84: Value<Ptr< CxxPair<i32, i32> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({ (md.as_pointer()).clone() } == { (mi.as_pointer()) })
                && ((temporary!(
                    __tmp_84,
                    (__tmp_84.as_pointer()).write(
                        Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .with(|__s| __s.first)
                    == 1))
        )
    };
    k = 0;
    let value_0: LvalueRef<Const<u32>> = ({
        temporary!(__tmp_85: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_85 = Rc::new(RefCell::new((k as i16))));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_85.as_pointer()).bind_lvalue_const().as_pointer();
                field_ptr!(
                    __map.with(|__m| __m.get(&__key)).expect("out of range!"),
                    second
                )
                .bind_lvalue()
            })
            .as_pointer()
        })
    })
    .bind_lvalue_const();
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
        (Map<Ptr<i32>, CxxPair<Ptr<i32>, i32>>),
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
        temporary!(__tmp_86: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                temporary!(__tmp_86 = Rc::new(RefCell::new((pk2.as_pointer()))));
                ({
                    let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_86.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            }
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
    {
        temporary!(__tmp_87: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_87 = Rc::new(RefCell::new((pk2.as_pointer()))));
                (({
                    let __map = (ptr_counts.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_87.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } == 6)
        )
    };
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        object!(t, (Map<i64, CxxPair<i64, i32>>), |t| (t.clone())
            .write(Map::new()));
        {
            temporary!(__tmp_88: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_88 = Rc::new(RefCell::new(1_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_88.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            }
            .write(5)
        };
        {
            temporary!(__tmp_89: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                {
                    temporary!(__tmp_89 = Rc::new(RefCell::new(2_i64)));
                    ({
                        let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_89.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                }
                .with_mut(|__v| *__v = *__v + 3)
            }
        };
        {
            temporary!(__tmp_90: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_90 = Rc::new(RefCell::new(3_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_90.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            }
            .with_mut(|__v| __v.postfix_inc())
        };
        let r : LvalueRef<i32 > = ({ temporary!(__tmp_91: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));({ temporary!(__tmp_91 = Rc::new(RefCell::new(1_i64 ))); ({let __map = (t .as_pointer() ).bind_lvalue().as_pointer(); let __key = (__tmp_91.as_pointer()).bind_rvalue().as_pointer(); __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))} ).as_pointer() }) } ).bind_lvalue() ;
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_92: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_92 = Rc::new(RefCell::new(2_i64)));
                ({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_92.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
            })
        };
        p.write(4);
        {
            temporary!(__tmp_93: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_2(
                    ({
                        temporary!(__tmp_93 = Rc::new(RefCell::new(3_i64)));
                        ({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_93.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                    })
                    .bind_lvalue(),
                )
            })
        };
        {
            temporary!(__tmp_94: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_95: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            swap(
                ({
                    temporary!(__tmp_94 = Rc::new(RefCell::new(1_i64)));
                    ({
                        let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_94.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                })
                .bind_lvalue(),
                ({
                    temporary!(__tmp_95 = Rc::new(RefCell::new(2_i64)));
                    ({
                        let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_95.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                })
                .bind_lvalue(),
            )
        };
        let mut x: i32 = {
            temporary!(__tmp_96: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_97: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_96 = Rc::new(RefCell::new(1_i64)));
                (({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_96.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            } + {
                temporary!(__tmp_97 = Rc::new(RefCell::new(2_i64)));
                (({
                    let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_97.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                })
                .as_pointer()
                .read())
            })
        };
        {
            temporary!(__tmp_98: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_99: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            assert!(
                ((((x == 10)
                    && ({
                        temporary!(__tmp_98 = Rc::new(RefCell::new(1_i64)));
                        (({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_98.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                        .read())
                    } == 4))
                    && ({
                        temporary!(__tmp_99 = Rc::new(RefCell::new(2_i64)));
                        (({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_99.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                        .read())
                    } == 6))
                    && ({
                        temporary!(__tmp_100 = Rc::new(RefCell::new(3_i64)));
                        (({
                            let __map = (t.as_pointer()).bind_lvalue().as_pointer();
                            let __key = (__tmp_100.as_pointer()).bind_rvalue().as_pointer();
                            __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                        })
                        .as_pointer()
                        .read())
                    } == 2))
            )
        };
    }
    ({ map_scalar_keys_3() });
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, i32>>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for CxxPair<i32, i32>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, i32>>>,
        mut p: Ptr<CxxPair<i32, i32>>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxPair<i32, i32>>();
            {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__p.clone()), first),
                    (args_2.read()),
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
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, i32>>,
        (RvalueRef<CxxPair<i32, i32>>,),
        OrphanRuleMarker,
    > for CxxPair<i32, i32>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, i32>>>,
        mut p: Ptr<CxxPair<i32, i32>>,
        __args: (RvalueRef<CxxPair<i32, i32>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxPair<i32, i32>>();
            Constructor::construct(
                (__p.clone()),
                (((args.as_pointer()).clone()).bind_rvalue(),),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Point>>,
        (LvalueRef<i32>, RvalueRef<Point>),
        OrphanRuleMarker,
    > for CxxPair<i32, Point>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxPair<i32, Point>>>,
        mut p: Ptr<CxxPair<i32, Point>>,
        __args: (LvalueRef<i32>, RvalueRef<Point>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxPair<i32, Point>>();
            {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__p.clone()), first),
                    (args_2.read()),
                );
                <Point as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__p.clone()), second),
                    args_3.read(),
                )
            };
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
pub fn __cpp2rust_init_globals() {}

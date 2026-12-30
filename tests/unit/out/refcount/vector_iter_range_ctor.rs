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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Degrees {
    #[offset(0)]
    pub value: i32,
}
impl Degrees {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Reading {
    #[offset(0)]
    pub raw_: i32,
}
impl Reading {
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.raw_) as i64) * 10_i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub hits: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Observer {
    #[offset(0)]
    pub seen: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Observer {
    pub fn constructor_1(this: Ptr<Self>, c: LvalueRef<Counter>) {
        let c = c.as_pointer();
        field!(this, seen).write(field!(c, hits).with_mut(|__v| __v.postfix_inc()));
        field!(this, mutated).write(true);
    }
    pub fn constructor_2(this: Ptr<Self>, c: LvalueRef<Const<Counter>>) {
        let c = c.as_pointer();
        field!(this, seen).write(c.with(|__s| __s.hits));
        field!(this, mutated).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Entry {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub mutated: bool,
}
impl Entry {
    pub fn constructor_1(this: Ptr<Self>, e: LvalueRef<(Value<i32>, Value<i32>)>) {
        let e = e.as_pointer();
        field!(this, key).write(
            ((((e).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
            .as_pointer()
            .read()),
        );
        field!(this, mutated).write(true);
        (((e).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    }
    pub fn constructor_2(this: Ptr<Self>, e: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let e = e.as_pointer();
        field!(this, key).write(
            ((((e).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
            .as_pointer()
            .read()),
        );
        field!(this, mutated).write(false);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(v1, (CxxVector<u32>), |v1| {
        temporary!(__tmp_0: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v1.clone()), ());
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v1.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v1.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_0 = Rc::new(RefCell::new(decay_copy(src.as_pointer().bind_lvalue())))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        decay_copy(src.as_pointer().bind_lvalue()).offset((3) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!((CxxVector::size((v1.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1_u32)
            && ((CxxVector::element((v1.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2_u32))
            && ((CxxVector::element((v1.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3_u32))
    );
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_2: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v2.clone()), ());
            let __pos: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(CxxVector::end((v2.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v2.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_2 = Rc::new(RefCell::new(decay_copy(src.as_pointer().bind_lvalue())))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
                        decay_copy(src.as_pointer().bind_lvalue()).offset((3) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!((CxxVector::size((v2.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1_u64)
            && ((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2_u64))
            && ((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3_u64))
    );
    object!(v3, (CxxVector<i32>), |v3| {
        temporary!(__tmp_4: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v3.clone()), ());
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((v3.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v3.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(decay_copy(src.as_pointer().bind_lvalue())))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_5 = Rc::new(RefCell::new(
                        decay_copy(src.as_pointer().bind_lvalue()).offset((3) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((CxxVector::element((v3.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1)
            && ((CxxVector::element((v3.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2))
            && ((CxxVector::element((v3.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3))
    );
    let src1: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u32, 2_u32, 3_u32])));
    object!(v4, (CxxVector<u32>), |v4| {
        temporary!(__tmp_6: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v4.clone()), ());
            let __pos: Value<RandomAccessIterator<u32>> =
                Rc::new(RefCell::new(CxxVector::end((v4.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v4.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_6 = Rc::new(RefCell::new(decay_copy(
                        src1.as_pointer().bind_lvalue_const()
                    )))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        decay_copy((src1.as_pointer()).bind_lvalue_const()).to_end()
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!((CxxVector::size((v4.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((CxxVector::element((v4.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1_u32)
            && ((CxxVector::element((v4.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2_u32))
            && ((CxxVector::element((v4.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3_u32))
    );
    let mut lit_end: Ptr<i8> =
        decay_copy((&[97_i8, 98_i8, 99_i8, 0_i8]).bind_lvalue_const()).to_end();
    assert!(((((lit_end.offset(-((1) as isize))).read()) as i32) == (('\0' as i8) as i32)));
    assert!(((((lit_end.offset(-((4) as isize))).read()) as i32) == (('a' as i8) as i32)));
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        10_u8, 20_u8, 30_u8, 40_u8, 50_u8,
    ])));
    let mut start: Ptr<u8> = decay_copy(buf.as_pointer().bind_lvalue());
    let mut len: usize = 5_usize;
    object!(v5, (CxxVector<u8>), |v5| {
        temporary!(__tmp_8: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v5.clone()), ());
            let __pos: Value<RandomAccessIterator<u8>> =
                Rc::new(RefCell::new(CxxVector::end((v5.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v5.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_8 = Rc::new(RefCell::new((start).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_9 = Rc::new(RefCell::new(start.offset((len) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    assert!((CxxVector::size((v5.as_pointer()).bind_lvalue_const()) == 5_usize));
    assert!(
        ((((CxxVector::element((v5.as_pointer()).bind_lvalue(), (0_usize)).read()) as i32) == 10)
            && (((CxxVector::element((v5.as_pointer()).bind_lvalue(), (4_usize)).read()) as i32)
                == 50))
    );
    object!(m, (Map<i32, (Value<i32>, Value<i32>)>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new(1)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_10.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(10)
    };
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_11 = Rc::new(RefCell::new(2)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_11.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(20)
    };
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_12 = Rc::new(RefCell::new(3)));
            ({
                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                let __key = (__tmp_12.as_pointer()).bind_rvalue().as_pointer();
                __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
            })
            .as_pointer()
        }
        .write(30)
    };
    object!(v6, (CxxVector<(Value<i32>, Value<i32>)>), |v6| {
        temporary!(__tmp_13: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v6.clone()), ());
            let __pos: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(CxxVector::end((v6.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v6.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_13,
                    (__tmp_13.as_pointer())
                        .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_14,
                    (__tmp_14.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.0.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read())
            == 1)
            && (((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 10))
    );
    assert!(
        ((((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (2_usize))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.0.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read())
            == 3)
            && (((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 30))
    );
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<(Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v6.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_15,
                    Constructor::construct(
                        (__tmp_15.as_pointer()),
                        ((temporary!(__tmp_16, {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_16.as_pointer()),
                                (temporary!(
                                    __tmp_17,
                                    (__tmp_17.as_pointer())
                                        .write(CxxVector::begin((v6.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer())
                        .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_19,
                    (__tmp_19.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!((CxxVector::size((v6.as_pointer()).bind_lvalue_const()) == 6_usize));
    assert!(
        (((((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.0.as_pointer())
            .bind_lvalue_const())
        .as_pointer()
        .read())
            == 1)
            && (((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.0.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 3))
            && (((((CxxVector::element((v6.as_pointer()).bind_lvalue(), (4_usize)))
                .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.0.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 2))
    );
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    object!(v7, (CxxVector<Degrees>), |v7| {
        temporary!(__tmp_20: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v7.clone()), ());
            let __pos: Value<RandomAccessIterator<Degrees>> =
                Rc::new(RefCell::new(CxxVector::end((v7.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v7.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_20 = Rc::new(RefCell::new(decay_copy(ints.as_pointer().bind_lvalue())))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_21 = Rc::new(RefCell::new(
                        decay_copy(ints.as_pointer().bind_lvalue()).offset((3) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((CxxVector::element((v7.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.value)
            == 5)
    );
    let readings: Value<Box<[Reading]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Reading { raw_: 4 },
        Reading { raw_: 5 },
    ])));
    object!(v8, (CxxVector<i64>), |v8| {
        temporary!(__tmp_22: Value<Ptr< Reading > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<Ptr< Reading > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v8.clone()), ());
            let __pos: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(CxxVector::end((v8.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v8.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_22 = Rc::new(RefCell::new(decay_copy(
                        readings.as_pointer().bind_lvalue()
                    )))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_23 = Rc::new(RefCell::new(
                        decay_copy(readings.as_pointer().bind_lvalue()).offset((2) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((CxxVector::element((v8.as_pointer()).bind_lvalue(), (0_usize)).read()) == 40_i64)
            && ((CxxVector::element((v8.as_pointer()).bind_lvalue(), (1_usize)).read()) == 50_i64))
    );
    let counters: Value<Box<[Counter]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Counter { hits: 1 },
        Counter { hits: 2 },
    ])));
    object!(v9, (CxxVector<Observer>), |v9| {
        temporary!(__tmp_24: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v9.clone()), ());
            let __pos: Value<RandomAccessIterator<Observer>> =
                Rc::new(RefCell::new(CxxVector::end((v9.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v9.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_24 = Rc::new(RefCell::new(decay_copy(
                        counters.as_pointer().bind_lvalue()
                    )))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
                        decay_copy(counters.as_pointer().bind_lvalue()).offset((2) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((CxxVector::element((v9.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.mutated))
            && ((CxxVector::element((v9.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.seen)
                == 2))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    let mut const_counters: Ptr<Counter> = decay_copy(counters.as_pointer().bind_lvalue());
    object!(v10, (CxxVector<Observer>), |v10| {
        temporary!(__tmp_26: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<Ptr< Counter > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v10.clone()), ());
            let __pos: Value<RandomAccessIterator<Observer>> =
                Rc::new(RefCell::new(CxxVector::end((v10.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v10.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_26 = Rc::new(RefCell::new((const_counters).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_27 = Rc::new(RefCell::new(const_counters.offset((2) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    assert!(
        (((!((CxxVector::element((v10.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.mutated)))
            && ((CxxVector::element((v10.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.seen)
                == 3))
            && ({ (*counters.borrow())[(1) as usize].hits } == 3))
    );
    {
        temporary!(__tmp_29: Value<RandomAccessIterator<Observer> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<Observer> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Observer>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (v10.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_28,
                    Constructor::construct(
                        (__tmp_28.as_pointer()),
                        ((temporary!(
                            __tmp_29,
                            (__tmp_29.as_pointer())
                                .write(CxxVector::begin((v10.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(decay_copy(
                    counters.as_pointer().bind_lvalue(),
                ))))
                .as_pointer())
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(
                    decay_copy(counters.as_pointer().bind_lvalue()).offset((1) as isize),
                )))
                .as_pointer())
                .bind_parameter_object(),
            ));
        }
    };
    assert!(
        (((CxxVector::element((v10.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.mutated))
            && ({ (*counters.borrow())[(0) as usize].hits } == 3))
    );
    object!(v11, (CxxVector<Entry>), |v11| {
        temporary!(__tmp_30: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v11.clone()), ());
            let __pos: Value<RandomAccessIterator<Entry>> =
                Rc::new(RefCell::new(CxxVector::end((v11.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v11.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_30,
                    (__tmp_30.as_pointer())
                        .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_31,
                    (__tmp_31.as_pointer())
                        .write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((CxxVector::element((v11.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.mutated))
                && ((CxxVector::element((v11.as_pointer()).bind_lvalue(), (2_usize)))
                    .as_pointer()
                    .with(|__s| __s.key)
                    == 3))
                && ({
                    temporary!(__tmp_32 = Rc::new(RefCell::new(3)));
                    (({
                        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_32.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                    .read())
                } == 31))
        )
    };
    let cm: Ptr<Map<i32, (Value<i32>, Value<i32>)>> = m.as_pointer();
    object!(v12, (CxxVector<Entry>), |v12| {
        temporary!(__tmp_33: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((v12.clone()), ());
            let __pos: Value<RandomAccessIterator<Entry>> =
                Rc::new(RefCell::new(CxxVector::end((v12.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v12.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(
                    __tmp_33,
                    (__tmp_33.as_pointer())
                        .write(Map::begin(((cm).clone()).bind_lvalue_const().as_pointer()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_34,
                    (__tmp_34.as_pointer())
                        .write(Map::end(((cm).clone()).bind_lvalue_const().as_pointer()))
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((!((CxxVector::element((v12.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.mutated)))
                && ({
                    temporary!(__tmp_35 = Rc::new(RefCell::new(3)));
                    (({
                        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                        let __key = (__tmp_35.as_pointer()).bind_rvalue().as_pointer();
                        __map.with_mut(|__m| __m.subscript_move(__key, || 0_i32))
                    })
                    .as_pointer()
                    .read())
                } == 31))
        )
    };
    return 0;
}
impl Constructor<(LvalueRef<i32>,)> for Degrees {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Degrees::constructor_1(__return.clone(), (args.read()));
    }
}
impl Constructor<(LvalueRef<Counter>,)> for Observer {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Counter>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Observer::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Counter>>,)> for Observer {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Counter>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Observer::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<(Value<i32>, Value<i32>)>,)> for Entry {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<(Value<i32>, Value<i32>)>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Entry::constructor_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<(Value<i32>, Value<i32>)>>,)> for Entry {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<(Value<i32>, Value<i32>)>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Entry::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Degrees {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl ConversionFunction<i64> for Reading {
    fn convert(__return: Ptr<i64>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_i64(LvalueRef::bind((from).clone())) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Observer {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Entry {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Chunk {
    #[offset(0)]
    pub data: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Writer {
    #[offset(0)]
    #[byte_size(8)]
    pub output: Ptr<CxxVector<Chunk>>,
    #[offset(8)]
    #[byte_size(4)]
    pub chunk: Chunk,
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct JPEGData {
    #[offset(0)]
    #[byte_size(24)]
    pub com_data: CxxVector<CxxVector<u8>>,
    #[offset(24)]
    #[byte_size(24)]
    pub app_data: CxxVector<CxxVector<u8>>,
}
impl JPEGData {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<JPEGData>>) {
        Constructor::construct(
            (field_ptr!(this, com_data)),
            ((field_ptr!(_a0.as_pointer(), com_data)).bind_lvalue_const(),),
        );
        Constructor::construct(
            (field_ptr!(this, app_data)),
            ((field_ptr!(_a0.as_pointer(), app_data)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<JPEGData>) {
        Constructor::construct(
            (field_ptr!(this, com_data)),
            ((field_ptr!(_a0.as_pointer(), com_data)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, app_data)),
            ((field_ptr!(_a0.as_pointer(), app_data)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, com_data)), ());
        Constructor::construct((field_ptr!(this, app_data)), ());
    }
}
pub fn push_param_0(mut dest: Ptr<CxxVector<CxxVector<u8>>>) {
    {
        temporary!(__tmp_0: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ((dest).clone()).bind_lvalue(),
            (temporary!(__tmp_0, Constructor::construct((__tmp_0.as_pointer()), ()))).bind_rvalue(),
        )
    };
}
pub fn push_local_from_field_1(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        temporary!(__tmp_2: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ((dest).clone()).bind_lvalue(),
            (temporary!(__tmp_1, {
                Constructor::construct((__tmp_1.as_pointer()), ());
                let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::end(
                    (__tmp_1.as_pointer()).bind_lvalue(),
                )));
                CxxVector::insert_iterators(
                    (__tmp_1.as_pointer()).bind_lvalue(),
                    ParameterObject::bind(__pos.as_pointer()),
                    (temporary!(
                        __tmp_2 =
                            Rc::new(RefCell::new(decay_copy(head.as_pointer().bind_lvalue())))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_3 = Rc::new(RefCell::new(
                            decay_copy(head.as_pointer().bind_lvalue()).offset((3) as isize)
                        ))
                    ))
                    .bind_parameter_object(),
                );
            }))
            .bind_rvalue(),
        )
    };
}
pub fn shrink_through_ptr_2(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::shrink_to_fit(((comps).clone()).bind_lvalue());
}
pub fn nested_push_move_3(mut bw: Ptr<Writer>) {
    CxxVector::push_back_rvalue(
        (bw.with(|__s| __s.output.clone())).bind_lvalue(),
        (((field_ptr!(bw, chunk)).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
}
pub fn emplace_local_from_field_4(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    CxxVector::emplace_back(
        ((dest).clone()).bind_lvalue(),
        (
            head.as_pointer(),
            <RvalueRef<Ptr<u8>>>::bind(
                (Rc::new(RefCell::new(
                    decay_copy(head.as_pointer().bind_lvalue()).offset((3) as isize),
                )))
                .as_pointer(),
            ),
        ),
    );
}
pub fn nested_emplace_move_5(mut bw: Ptr<Writer>) {
    CxxVector::emplace_back((bw.with(|__s| __s.output.clone())).bind_lvalue(), {
        (*((field_ptr!(bw, chunk)).bind_lvalue())
            .as_pointer()
            .upgrade()
            .deref())
    });
}
pub fn self_ref_push_6(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::push_back(
        ((comps).clone()).bind_lvalue(),
        ((CxxVector::front(((comps).clone()).bind_lvalue())).as_pointer()).bind_lvalue_const(),
    );
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl Pair {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut a: i32) {
        field!(this, first).write(a);
        field!(this, second).write(0);
    }
    pub fn constructor_3(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, first).write(a);
        field!(this, second).write((b * 2));
    }
}
impl Default for Pair {
    fn default() -> Self {
        {
            Pair {
                first: -1_i32,
                second: -1_i32,
            }
        }
    }
}
pub fn emplace_ctor_args_7(mut pairs: Ptr<CxxVector<Pair>>) {
    CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), <Pair>::default());
    CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), {
        let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Pair::constructor_2(__v.as_pointer(), 3);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(4))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(5))).as_pointer()),
        ),
    );
}
pub fn emplace_reads_last_8(mut pairs: Ptr<CxxVector<Pair>>) {
    let k: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(k.as_pointer()),
            <RvalueRef<i32>>::bind(
                ({ Rc::new(RefCell::new((*k.borrow_mut()).postfix_inc())) }).as_pointer(),
            ),
        ),
    );
}
pub fn emplace_deque_9(mut queue: Ptr<Vec<Pair>>) {
    deque_emplace_back::<Pair, CxxAllocator<Pair>, _, _>(
        ((queue).clone()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(6))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(7))).as_pointer()),
        ),
    )
    .bind_lvalue();
    deque_emplace_back::<Pair, CxxAllocator<Pair>, _, _>(
        ((queue).clone()).bind_lvalue(),
        <Pair>::default(),
    )
    .bind_lvalue();
}
pub fn emplace_deque_self_read_10(queue: LvalueRef<Vec<Pair>>) {
    deque_emplace_back::<Pair, CxxAllocator<Pair>, _, _>(
        ((queue.as_pointer()).clone()).bind_lvalue(),
        {
            (*(((queue.as_pointer()).clone())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer()
            .upgrade()
            .deref())
        },
    )
    .bind_lvalue();
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Option<Value<i32>>,
}
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        (field_ptr!(this, value)).write(
            (field_ptr!(_a0.as_pointer(), value))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, value)).write(None);
    }
}
pub fn emplace_deque_self_move_11(queue: LvalueRef<Vec<Owner>>) {
    deque_emplace_back::<Owner, CxxAllocator<Owner>, _, _>(
        ((queue.as_pointer()).clone()).bind_lvalue(),
        (((((((queue.as_pointer()).clone())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .bind_lvalue())
        .as_pointer())
        .bind_lvalue())
        .clone())
        .bind_rvalue(),),
    )
    .bind_lvalue();
}
pub fn emplace_scalar_12(mut values: Ptr<CxxVector<i64>>, x: i32) {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    CxxVector::emplace_back(((values).clone()).bind_lvalue(), 0_i64);
    CxxVector::emplace_back(((values).clone()).bind_lvalue(), { ((*x.borrow()) as i64) });
}
pub fn emplace_ref_through_ptr_13(mut pairs: Ptr<CxxVector<Pair>>) {
    let p: LvalueRef<Pair> = ((CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    ))
    .clone())
    .bind_lvalue();
    field!(p, second).write(3);
    {
        field!(
            (CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), {
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_2(__v.as_pointer(), 4);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }))
            .as_pointer(),
            second
        )
        .with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn emplace_addr_14(values: LvalueRef<CxxVector<i32>>) -> Ptr<i32> {
    return ((CxxVector::emplace_back(((values.as_pointer()).clone()).bind_lvalue(), 9))
        .as_pointer());
}
pub fn emplace_self_reads_15(mut values: Ptr<CxxVector<i64>>, mut pairs: Ptr<CxxVector<Pair>>) {
    CxxVector::emplace_back(
        ((values).clone()).bind_lvalue(),
        ((CxxVector::size(((values).clone()).bind_lvalue_const())) as i64),
    );
    CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), {
        (*(CxxVector::element(((pairs).clone()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .upgrade()
            .deref())
    });
    CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(field_ptr!(
                (CxxVector::back(((pairs).clone()).bind_lvalue())).as_pointer(),
                first
            )),
            <RvalueRef<i32>>::bind(
                (Rc::new(RefCell::new(
                    ((CxxVector::size(((pairs).clone()).bind_lvalue_const())) as i32),
                )))
                .as_pointer(),
            ),
        ),
    );
}
pub fn emplace_ref_self_read_16(values: LvalueRef<CxxVector<i64>>) -> LvalueRef<i64> {
    return ((CxxVector::emplace_back(
        ((values.as_pointer()).clone()).bind_lvalue(),
        (CxxVector::front(((values.as_pointer()).clone()).bind_lvalue()).read()),
    ))
    .clone())
    .bind_lvalue();
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Bytes {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<CxxVector<u8>>,
    #[offset(24)]
    #[byte_size(3)]
    #[array_len(3)]
    pub b: Box<[u8]>,
}
impl Bytes {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Bytes>>) {
        Constructor::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0.as_pointer(), v)).bind_lvalue_const(),),
        );
        field!(this, b).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| (*_a0.upgrade().deref()).b[(__i) as usize],
        )));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Bytes>) {
        Constructor::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0.as_pointer(), v)).bind_rvalue(),),
        );
        field!(this, b).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| (*_a0.upgrade().deref()).b[(__i) as usize],
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, v)), ());
        field!(this, b).write((0..3).map(|_| 0_u8).collect::<Box<[u8]>>());
    }
}
pub fn emplace_from_element_17(mut v: Ptr<CxxVector<CxxVector<u8>>>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(CxxVector::data(
        ((CxxVector::element(((v).clone()).bind_lvalue(), (0_usize))).as_pointer()).bind_lvalue(),
    )));
    CxxVector::emplace_back(
        ((v).clone()).bind_lvalue(),
        (
            <LvalueRef<Ptr<u8>>>::bind(p.as_pointer()),
            <RvalueRef<Ptr<u8>>>::bind(
                (Rc::new(RefCell::new((*p.borrow()).offset((3) as isize)))).as_pointer(),
            ),
        ),
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Plain {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(2)]
    pub b: Box<[f64]>,
}
pub fn emplace_plain_18(mut v: Ptr<CxxVector<Plain>>) {
    let p: Value<Plain> = Rc::new(RefCell::new(Plain {
        a: 1,
        b: Box::<[_]>::from([2_f64, 3_f64]),
    }));
    CxxVector::emplace_back(((v).clone()).bind_lvalue(), { (*p.borrow()).clone() });
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct FromArray {
    #[offset(0)]
    pub n: i32,
}
impl FromArray {
    pub fn constructor_1(this: Ptr<Self>, a: Ptr<Box<[i32]>>) {
        field!(this, n).write(0);
        {
            let __begin1: Value<Ptr<i32>> =
                Rc::new(RefCell::new(decay_copy((a).clone().bind_lvalue_const())));
            let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
                decay_copy((a).clone().bind_lvalue_const()).offset((3_i64) as isize),
            ));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut x: i32 = ((*__begin1.borrow()).read());
                {
                    field!(this, n).with_mut(|__v| *__v = *__v + x)
                };
            }
        }
    }
    pub fn constructor_2(this: Ptr<Self>, a: Ptr<Box<[i32]>>) {
        field!(this, n).write((elem!(decay_copy((a).clone().bind_lvalue()), 0).read()));
        elem!(decay_copy((a).clone().bind_lvalue()), 0).write(0);
    }
}
pub fn emplace_from_arrays_19() {
    let constant: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([7, 8])));
    object!(v, (CxxVector<FromArray>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), (constant.as_pointer(),));
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (array.as_pointer(), OverloadMarker::<1>),
    );
    assert!(
        ({
            (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.n)
                == 15)
                && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                    .as_pointer()
                    .with(|__s| __s.n)
                    == 7))
                && ((*array.borrow())[(0) as usize] == 0)
        })
    );
    {
        temporary!(__tmp_4: Value<Option<Value<FromArray>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_4,
                (__tmp_4.as_pointer()).write(Some(new_object::<FromArray, _, _>((
                    constant.as_pointer(),
                ))))
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<FromArray>>| __p.as_pointer())
            .with(|__s| __s.n)
                == 15)
        )
    };
    object!(strings, (CxxVector<Vec<i8>>), |strings| {
        Constructor::construct((strings.clone()), ())
    });
    CxxVector::emplace_back(
        (strings.as_pointer()).bind_lvalue(),
        (Ptr::<Box<[i8]>>::from_string_literal(b"abc"),),
    );
    assert!(
        (((CxxVector::element((strings.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abc").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
}
thread_local!(
    pub static all_counted_20: Value<Ptr<CxxVector<Counted>>> =
        Rc::new(RefCell::new(Ptr::<CxxVector<Counted>>::null()));
);
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub seen: usize,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, seen).write(CxxVector::size(
            ({ (*all_counted_20.with(Value::clone).borrow()).clone() }).bind_lvalue_const(),
        ));
    }
}
impl Counted {}
pub fn emplace_counted_21(mut v: Ptr<CxxVector<Counted>>) {
    CxxVector::emplace_back(
        ((v).clone()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
}
pub fn emplace_from_sibling_22(mut s: Ptr<Bytes>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(decay_copy(field_ptr!(s, b).bind_lvalue())));
    let mut v: Ptr<CxxVector<CxxVector<u8>>> = (field_ptr!(s, v));
    CxxVector::emplace_back(
        ((v).clone()).bind_lvalue(),
        (
            <LvalueRef<Ptr<u8>>>::bind(p.as_pointer()),
            <RvalueRef<Ptr<u8>>>::bind(
                (Rc::new(RefCell::new((*p.borrow()).offset((3) as isize)))).as_pointer(),
            ),
        ),
    );
}
pub fn push_addresses_23(
    mut dest: Ptr<CxxVector<Ptr<Chunk>>>,
    chunks: LvalueRef<CxxVector<Chunk>>,
) {
    {
        object!(__begin1, (RandomAccessIterator<Chunk>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                ((chunks.as_pointer()).clone()).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<Chunk>), |__end1| (__end1
            .clone())
        .write(CxxVector::end(
            ((chunks.as_pointer()).clone()).bind_lvalue()
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let chunk: LvalueRef<Chunk> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())).clone())
                    .bind_lvalue();
            CxxVector::push_back_rvalue(
                ((dest).clone()).bind_lvalue(),
                ((Rc::new(RefCell::new((chunk.as_pointer()).clone()))).as_pointer()).bind_rvalue(),
            );
        }
    }
}
pub fn push_values_24(v: LvalueRef<CxxVector<i32>>) {
    let x: Value<i32> = Rc::new(RefCell::new(3));
    CxxVector::push_back(
        ((v.as_pointer()).clone()).bind_lvalue(),
        (x.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::emplace_back(((v.as_pointer()).clone()).bind_lvalue(), { (*x.borrow()) });
    CxxVector::push_back_rvalue(
        ((v.as_pointer()).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert(
                ((v.as_pointer()).clone()).bind_lvalue(),
                (temporary!(
                    __tmp_5,
                    Constructor::construct(
                        (__tmp_5.as_pointer()),
                        ((temporary!(
                            __tmp_6,
                            (__tmp_6.as_pointer())
                                .write(CxxVector::begin(((v.as_pointer()).clone()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (x.as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                ((v.as_pointer()).clone()).bind_lvalue(),
                (temporary!(
                    __tmp_7,
                    Constructor::construct(
                        (__tmp_7.as_pointer()),
                        ((temporary!(
                            __tmp_8,
                            Addition::addition(
                                (__tmp_8.as_pointer()),
                                (temporary!(
                                    __tmp_9,
                                    (__tmp_9.as_pointer()).write(CxxVector::begin(
                                        ((v.as_pointer()).clone()).bind_lvalue()
                                    ))
                                ))
                                .bind_lvalue_const(),
                                ((Rc::new(RefCell::new(1_isize))).as_pointer())
                                    .bind_parameter_object()
                                    .as_pointer()
                                    .bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(9))).as_pointer()).bind_rvalue(),
            ));
        }
    };
    let chunk: Value<Chunk> = Rc::new(RefCell::new(Chunk {
        data: (*x.borrow()),
    }));
    object!(chunks, (CxxVector<Chunk>), |chunks| Constructor::construct(
        (chunks.clone()),
        ()
    ));
    CxxVector::push_back(
        (chunks.as_pointer()).bind_lvalue(),
        (chunk.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back_rvalue(
        (chunks.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Chunk { data: 4 }))).as_pointer()).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.data)
            == 3)
            && ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.data)
                == 4))
    );
}
pub fn push_self_reads_25(mut v: Ptr<CxxVector<i32>>) {
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ((CxxVector::size(((v).clone()).bind_lvalue_const())) as i32),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            if CxxVector::empty(((v).clone()).bind_lvalue_const()) {
                1
            } else {
                2
            },
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        ((CxxVector::back(((v).clone()).bind_lvalue())).as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                ((v).clone()).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        ((temporary!(
                            __tmp_11,
                            (__tmp_11.as_pointer())
                                .write(CxxVector::begin(((v).clone()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(
                    ({ (CxxVector::front(((v).clone()).bind_lvalue()).read()) } + {
                        (CxxVector::element(((v).clone()).bind_lvalue(), (1_usize)).read())
                    }),
                )))
                .as_pointer())
                .bind_rvalue(),
            ));
        }
    };
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Copied {
    #[offset(0)]
    pub n: i32,
}
impl Copied {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, n).write(x);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Copied>>) {
        field!(this, n).write((o.with(|__s| __s.n) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Copied>) {
        field!(this, n).write((o.with(|__s| __s.n) + 10));
    }
}
pub fn push_copied_26() {
    object!(v, (CxxVector<Copied>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (3_usize));
    object!(c, Copied::constructor_1(1));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (c.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_12: Value<Copied > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_12, Copied::constructor_1(__tmp_12.as_pointer(), 2))).bind_rvalue(),
        )
    };
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        (((c.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.n)
            == 2)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.n)
                == 12))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.n)
                == 11))
    );
}
pub fn fill_scalars_27() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        ((3_usize), (x.as_pointer()).bind_lvalue_const())
    ));
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        (5_usize),
        (x.as_pointer()).bind_lvalue_const(),
    );
    (*x.borrow_mut()) = 8;
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_fill(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_13,
                    Constructor::construct(
                        (__tmp_13.as_pointer()),
                        ((temporary!(
                            __tmp_14,
                            Addition::addition(
                                (__tmp_14.as_pointer()),
                                (temporary!(
                                    __tmp_15,
                                    (__tmp_15.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                ((Rc::new(RefCell::new(1_isize))).as_pointer())
                                    .bind_parameter_object()
                                    .as_pointer()
                                    .bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (2_usize),
                (x.as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    assert!(
        (((((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 7_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 8))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()) == 8))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (6_usize)).read()) == 4))
    );
    CxxVector::assign_fill(
        (v.as_pointer()).bind_lvalue(),
        (2_usize),
        (x.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        (4_usize),
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue_const(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 8))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 8))
    );
}
pub fn sum_const_parameter_28(v: ParameterObject<CxxVector<i32>>) -> i32 {
    let mut sum: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < CxxVector::size(((v.as_pointer()).clone()).bind_lvalue_const())) {
            'for_body: {
                sum +=
                    (CxxVector::element_const(((v.as_pointer()).clone()).bind_lvalue_const(), (i))
                        .read());
            }
            i.prefix_inc();
        }
    }
    return sum;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vecs, (CxxVector<CxxVector<u8>>), |vecs| {
        Constructor::construct((vecs.clone()), ())
    });
    ({ push_param_0((vecs.as_pointer())) });
    assert!((CxxVector::size((vecs.as_pointer()).bind_lvalue_const()) == 1_usize));
    assert!(
        (CxxVector::empty(
            ((CxxVector::element((vecs.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue_const()
        ))
    );
    object!(jpg, JPEGData::constructor_1());
    ({ push_local_from_field_1((jpg.as_pointer()), true) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        (CxxVector::size(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        )
        .read()) as i32)
            == 1)
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == 2)
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .read()) as i32)
            == 3)
    );
    assert!((CxxVector::empty((field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue_const())));
    object!(chunks, (CxxVector<Chunk>), |chunks| Constructor::construct(
        (chunks.clone()),
        ()
    ));
    ({ shrink_through_ptr_2((chunks.as_pointer())) });
    assert!((CxxVector::empty((chunks.as_pointer()).bind_lvalue_const())));
    let w: Value<Writer> = Rc::new(RefCell::new(<Writer>::default()));
    (*w.borrow_mut()).chunk.data = 42;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_push_move_3((w.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 1_usize));
    assert!(
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.data)
            == 42)
    );
    ({ emplace_local_from_field_4((jpg.as_pointer()), false) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        (CxxVector::size(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        )
        .read()) as i32)
            == 1)
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .read()) as i32)
            == 3)
    );
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue_const()) == 1_usize)
    );
    (*w.borrow_mut()).chunk.data = 99;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_emplace_move_5((w.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.data)
            == 99)
    );
    ({ self_ref_push_6((chunks.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (2_usize)))
            .as_pointer()
            .with(|__s| __s.data)
            == 42)
    );
    object!(reserved, (CxxVector<Chunk>), |reserved| {
        Constructor::construct((reserved.clone()), ())
    });
    CxxVector::reserve((reserved.as_pointer()).bind_lvalue(), (2_usize));
    CxxVector::push_back(
        (reserved.as_pointer()).bind_lvalue(),
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue_const(),
    );
    ({ self_ref_push_6((reserved.as_pointer())) });
    assert!((CxxVector::size((reserved.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (((CxxVector::element((reserved.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.data)
            == 99)
            && ((CxxVector::element((reserved.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.data)
                == 99))
    );
    object!(pairs, (CxxVector<Pair>), |pairs| Constructor::construct(
        (pairs.clone()),
        ()
    ));
    ({ emplace_ctor_args_7((pairs.as_pointer())) });
    assert!((CxxVector::size((pairs.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == -1_i32)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == -1_i32))
    );
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 3)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 0))
    );
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (2_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 4)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 10))
    );
    ({ emplace_reads_last_8((pairs.as_pointer())) });
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (3_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 6)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (3_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 10))
    );
    object!(queue, (Vec<Pair>), |queue| (queue.clone())
        .write(Vec::new()));
    ({ emplace_deque_9((queue.as_pointer())) });
    assert!(
        ((((queue.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.first)
            == 6)
            && (((queue.as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.second)
                == 14))
    );
    assert!(
        ((({
            let __p = (queue.as_pointer()).bind_lvalue().as_pointer();
            let __n = __p.with(|__v| __v.len()) - 1;
            __p.decay().offset(__n).bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.first)
            == -1_i32)
            && (({
                let __p = (queue.as_pointer()).bind_lvalue().as_pointer();
                let __n = __p.with(|__v| __v.len()) - 1;
                __p.decay().offset(__n).bind_lvalue()
            })
            .as_pointer()
            .with(|__s| __s.second)
                == -1_i32))
    );
    ({ emplace_deque_self_read_10(<LvalueRef<Vec<Pair>>>::bind(queue.as_pointer())) });
    assert!(
        ((({
            let __p = (queue.as_pointer()).bind_lvalue().as_pointer();
            let __n = __p.with(|__v| __v.len()) - 1;
            __p.decay().offset(__n).bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.first)
            == 6)
            && (({
                let __p = (queue.as_pointer()).bind_lvalue().as_pointer();
                let __n = __p.with(|__v| __v.len()) - 1;
                __p.decay().offset(__n).bind_lvalue()
            })
            .as_pointer()
            .with(|__s| __s.second)
                == 14))
    );
    object!(owners, (Vec<Owner>), |owners| (owners.clone())
        .write(Vec::new()));
    {
        temporary!(__tmp_16: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        deque_emplace_back::<Owner, CxxAllocator<Owner>, _, _>(
            (owners.as_pointer()).bind_lvalue(),
            (<RvalueRef<Owner>>::bind(temporary!(__tmp_16, {
                (field_ptr!(__tmp_16.as_pointer(), value)).write(Some(new_object::<i32, _, _>(3)));
            })),),
        )
        .bind_lvalue()
    };
    ({ emplace_deque_self_move_11(<LvalueRef<Vec<Owner>>>::bind(owners.as_pointer())) });
    assert!(
        (((field_ptr!(
            ((owners.as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer(),
            value
        ))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.is_none()))
            && (((field_ptr!(
                ({
                    let __p = (owners.as_pointer()).bind_lvalue().as_pointer();
                    let __n = __p.with(|__v| __v.len()) - 1;
                    __p.decay().offset(__n).bind_lvalue()
                })
                .as_pointer(),
                value
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
                == 3))
    );
    object!(values, (CxxVector<i64>), |values| Constructor::construct(
        (values.clone()),
        ()
    ));
    ({ emplace_scalar_12((values.as_pointer()), 7) });
    assert!((CxxVector::size((values.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), (0_usize)).read()) == 0_i64));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), (1_usize)).read()) == 7_i64));
    object!(ints, (CxxVector<i32>), |ints| Constructor::construct(
        (ints.clone()),
        ()
    ));
    CxxVector::emplace_back((ints.as_pointer()).bind_lvalue(), 0);
    let r: LvalueRef<i32> =
        ((CxxVector::emplace_back((ints.as_pointer()).bind_lvalue(), 1)).clone()).bind_lvalue();
    r.write(5);
    let mut q: Ptr<i32> =
        ({ emplace_addr_14(<LvalueRef<CxxVector<i32>>>::bind(ints.as_pointer())) });
    {
        q.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((CxxVector::size((ints.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), (1_usize)).read()) == 5))
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), (2_usize)).read()) == 10))
    );
    object!(ints_queue, (Vec<i32>), |ints_queue| (ints_queue.clone())
        .write(Vec::new()));
    {
        (deque_emplace_back::<i32, CxxAllocator<i32>, _, _>(
            (ints_queue.as_pointer()).bind_lvalue(),
            2,
        )
        .bind_lvalue())
        .as_pointer()
        .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(
        (((ints_queue.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .bind_lvalue()
            .read())
            == 5)
    );
    object!(more_pairs, (CxxVector<Pair>), |more_pairs| {
        Constructor::construct((more_pairs.clone()), ())
    });
    ({ emplace_ref_through_ptr_13((more_pairs.as_pointer())) });
    assert!(
        (((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 1)
            && ((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 3))
    );
    assert!(
        (((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 4)
            && ((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 1))
    );
    object!(self_values, (CxxVector<i64>), |self_values| {
        Constructor::construct(
            (self_values.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                decay_copy(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([7_i64])))).as_pointer())
                        .bind_lvalue_const(),
                ),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(self_pairs, (CxxVector<Pair>), |self_pairs| {
        Constructor::construct((self_pairs.clone()), ())
    });
    CxxVector::emplace_back(
        (self_pairs.as_pointer()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    ({ emplace_self_reads_15((self_values.as_pointer()), (self_pairs.as_pointer())) });
    {
        ({ emplace_ref_self_read_16(<LvalueRef<CxxVector<i64>>>::bind(self_values.as_pointer())) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1_i64)
    };
    assert!(
        (((CxxVector::size((self_values.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((self_values.as_pointer()).bind_lvalue(), (1_usize)).read())
                == 1_i64))
            && ((CxxVector::element((self_values.as_pointer()).bind_lvalue(), (2_usize)).read())
                == 8_i64))
    );
    assert!(
        (((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 1)
            && ((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 4))
    );
    assert!(
        (((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (2_usize)))
            .as_pointer()
            .with(|__s| __s.first)
            == 1)
            && ((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (2_usize)))
                .as_pointer()
                .with(|__s| __s.second)
                == 4))
    );
    object!(rows, (CxxVector<CxxVector<u8>>), |rows| {
        temporary!(__tmp_17: Value<Box<[ CxxVector<u8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::construct(
            (rows.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                decay_copy(
                    (temporary!(__tmp_17, {
                        Constructor::construct(
                            (decay_copy(__tmp_17.as_pointer().bind_lvalue()).offset(0)),
                            (((Rc::new(RefCell::new(CxxInitializerList::new(
                                decay_copy(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8]))))
                                        .as_pointer())
                                    .bind_lvalue_const(),
                                ),
                                3,
                            ))))
                            .as_pointer())
                            .bind_parameter_object(),),
                        );
                    }))
                    .bind_lvalue_const(),
                ),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    ({ emplace_from_element_17((rows.as_pointer())) });
    assert!(
        ((CxxVector::size((rows.as_pointer()).bind_lvalue_const()) == 2_usize)
            && (((CxxVector::element(
                ((CxxVector::element((rows.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                    .bind_lvalue(),
                (2_usize)
            )
            .read()) as i32)
                == 3))
    );
    object!(bytes, (Bytes), |bytes| {
        Constructor::construct((field_ptr!(bytes.clone(), v)), ());
        (field_ptr!(bytes.clone(), b)).write(Box::<[_]>::from([4_u8, 5_u8, 6_u8]));
    });
    ({ emplace_from_sibling_22((bytes.as_pointer())) });
    assert!(
        ((CxxVector::size((field_ptr!(bytes.as_pointer(), v)).bind_lvalue_const()) == 1_usize)
            && (((CxxVector::element(
                ((CxxVector::element(
                    (field_ptr!(bytes.as_pointer(), v)).bind_lvalue(),
                    (0_usize)
                ))
                .as_pointer())
                .bind_lvalue(),
                (2_usize)
            )
            .read()) as i32)
                == 6))
    );
    object!(plains, (CxxVector<Plain>), |plains| Constructor::construct(
        (plains.clone()),
        ()
    ));
    ({ emplace_plain_18((plains.as_pointer())) });
    assert!(
        (((CxxVector::element((plains.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.a)
            == 1)
            && ((array_elem!(
                (CxxVector::element((plains.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),
                b,
                1
            )
            .read())
                == 3_f64))
    );
    ({ emplace_from_arrays_19() });
    object!(counted, (CxxVector<Counted>), |counted| {
        Constructor::construct((counted.clone()), ())
    });
    all_counted_20.with(|rc| *rc.borrow_mut() = (counted.as_pointer()));
    ({ emplace_counted_21((counted.as_pointer())) });
    ({ emplace_counted_21((counted.as_pointer())) });
    assert!(
        (((CxxVector::element((counted.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.seen)
            == 0_usize)
            && ((CxxVector::element((counted.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.seen)
                == 1_usize))
    );
    object!(pointers, (CxxVector<Ptr<Chunk>>), |pointers| {
        Constructor::construct((pointers.clone()), ())
    });
    ({
        push_addresses_23(
            (pointers.as_pointer()),
            <LvalueRef<CxxVector<Chunk>>>::bind(chunks.as_pointer()),
        )
    });
    assert!(
        (((CxxVector::size((pointers.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((pointers.as_pointer()).bind_lvalue(), (0_usize)).read())
                == ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (0_usize)))
                    .as_pointer())))
            && ((CxxVector::element((pointers.as_pointer()).bind_lvalue(), (2_usize)).read())
                == ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (2_usize)))
                    .as_pointer())))
    );
    object!(pushed, (CxxVector<i32>), |pushed| Constructor::construct(
        (pushed.clone()),
        ()
    ));
    ({ push_values_24(<LvalueRef<CxxVector<i32>>>::bind(pushed.as_pointer())) });
    assert!(
        (((CxxVector::size((pushed.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (0_usize)).read()) == 3))
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (1_usize)).read()) == 9))
    );
    assert!(
        ((((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (2_usize)).read()) == 3)
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (3_usize)).read()) == 3))
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (4_usize)).read()) == 5))
    );
    ({ push_self_reads_25((pushed.as_pointer())) });
    assert!(
        ((CxxVector::size((pushed.as_pointer()).bind_lvalue_const()) == 9_usize)
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (0_usize)).read()) == 12))
    );
    assert!(
        ((((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (6_usize)).read()) == 5)
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (7_usize)).read()) == 2))
            && ((CxxVector::element((pushed.as_pointer()).bind_lvalue(), (8_usize)).read()) == 2))
    );
    ({ push_copied_26() });
    ({ fill_scalars_27() });
    {
        temporary!(__tmp_18: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_18,
                    Constructor::construct(
                        (__tmp_18.as_pointer()),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            decay_copy(
                                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                                    .as_pointer())
                                .bind_lvalue_const()
                            ),
                            3
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                );
                sum_const_parameter_28(ParameterObject::bind(__tmp_18.as_pointer()))
            }) == 6)
        )
    };
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (Ptr<Box<[u8]>>, RvalueRef<Ptr<u8>>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        mut p: Ptr<CxxVector<u8>>,
        __args: (Ptr<Box<[u8]>>, RvalueRef<Ptr<u8>>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<u8>>();
            {
                temporary!(__tmp_19: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_20: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    Constructor::construct((__p.clone()), ());
                    let __pos: Value<RandomAccessIterator<u8>> =
                        Rc::new(RefCell::new(CxxVector::end((__p.clone()).bind_lvalue())));
                    CxxVector::insert_iterators(
                        (__p.clone()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(
                            __tmp_19 =
                                Rc::new(RefCell::new(decay_copy((args_2).clone().bind_lvalue())))
                        ))
                        .bind_parameter_object(),
                        (temporary!(__tmp_20 = Rc::new(RefCell::new((args_3.read())))))
                            .bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Pair::constructor_3(__p.clone(), (args_2.read()), (args_3.read()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Pair::constructor_3(__p.clone(), (args_2.read()), (args_3.read()));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker> for Owner {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Owner::constructor_3(__p.clone(), ((args.as_pointer()).clone()).bind_rvalue());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (LvalueRef<Ptr<u8>>, RvalueRef<Ptr<u8>>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        mut p: Ptr<CxxVector<u8>>,
        __args: (LvalueRef<Ptr<u8>>, RvalueRef<Ptr<u8>>),
    ) {
        let (args_2, args_3) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<u8>>();
            {
                temporary!(__tmp_21: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_22: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    Constructor::construct((__p.clone()), ());
                    let __pos: Value<RandomAccessIterator<u8>> =
                        Rc::new(RefCell::new(CxxVector::end((__p.clone()).bind_lvalue())));
                    CxxVector::insert_iterators(
                        (__p.clone()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(__tmp_21 = Rc::new(RefCell::new((args_2.read())))))
                            .bind_parameter_object(),
                        (temporary!(__tmp_22 = Rc::new(RefCell::new((args_3.read())))))
                            .bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (Ptr<Box<[i32]>>,), OrphanRuleMarker>
    for FromArray
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (Ptr<Box<[i32]>>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            FromArray::constructor_1(__p.clone(), (args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (Ptr<Box<[i32]>>, OverloadMarker<1>),
        OrphanRuleMarker,
    > for FromArray
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (Ptr<Box<[i32]>>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            FromArray::constructor_2(__p.clone(), (args).clone());
            __p
        });
    }
}
impl ConstructibleFrom<(Ptr<Box<[i32]>>,), OrphanRuleMarker> for FromArray {
    fn construct_from(mut p: Ptr<Self>, __args: (Ptr<Box<[i32]>>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            FromArray::constructor_1(__p.clone(), (args).clone());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (Ptr<Box<[i8]>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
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
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Counted
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Counted::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl IsNothrowMoveConstructible for Chunk {
    type Type = TrueType;
}
impl IsCopyConstructible for Chunk {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Pair {
    type Type = TrueType;
}
impl IsCopyConstructible for Pair {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Plain {
    type Type = TrueType;
}
impl IsCopyConstructible for Plain {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for FromArray {
    type Type = TrueType;
}
impl IsCopyConstructible for FromArray {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Counted {
    type Type = TrueType;
}
impl IsCopyConstructible for Counted {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Copied {
    type Type = FalseType;
}
impl IsCopyConstructible for Copied {
    type Type = TrueType;
}
impl Constructor<(RvalueRef<Self>,)> for Chunk {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Chunk {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Plain {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for FromArray {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Copied {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Copied::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Copied {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Copied::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = all_counted_20.with(|_| ());
}

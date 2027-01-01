#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub x: i32,
}
pub unsafe fn copy_0(mut copy_vector: ParameterObject<CxxVector<i32>>) {}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Foo {
    pub a: CxxVector<i32>,
    pub b: CxxVector<i32>,
}
impl Foo {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Foo>>) {
        Constructor::construct((&raw mut (*this).a), ((&(*_a0).a).bind_lvalue_const(),));
        Constructor::construct((&raw mut (*this).b), ((&(*_a0).b).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Foo>) {
        Constructor::construct((&raw mut (*this).a), ((&mut (*_a0).a).bind_rvalue(),));
        Constructor::construct((&raw mut (*this).b), ((&mut (*_a0).b).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).a), ());
        Constructor::construct((&raw mut (*this).b), ());
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Wrapped {
    pub v: i32,
}
impl Wrapped {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub unsafe fn exchange_1(mut x: LvalueRef<CxxVector<i32>>, mut y: LvalueRef<CxxVector<i32>>) {
    Swappable::swap(
        (x.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
        (y.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
    );
}
pub unsafe fn assign_lists_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            let __this = (&mut v).bind_lvalue().as_ptr();
            CxxVector::assign_list(
                LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                (temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        (temporary!(
                            __tmp_1 = [
                                (CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()),
                                (CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()),
                                7,
                            ]
                        ))
                        .bind_lvalue_const()
                        .as_const_ptr()
                        .cast::<i32>(),
                        3
                    )
                ))
                .bind_parameter_object(),
            );
            __this.bind_lvalue()
        }
    };
    assert!(
        (((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (7)))
    );
    let mut assigned: LvalueRef<CxxVector<i32>> = <LvalueRef<CxxVector<i32>>>::bind({
        temporary!(__tmp_3: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        (({
            let __this = (&mut v).bind_lvalue().as_ptr();
            CxxVector::assign_list(
                LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                (temporary!(
                    __tmp_2 = CxxInitializerList::new(
                        (temporary!(__tmp_3 = [5, 6,]))
                            .bind_lvalue_const()
                            .as_const_ptr()
                            .cast::<i32>(),
                        2
                    )
                ))
                .bind_parameter_object(),
            );
            __this.bind_lvalue()
        })
        .as_ptr() as *mut CxxVector<i32>)
    });
    CxxVector::push_back_rvalue(
        (assigned.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
        (&mut (8)).bind_rvalue(),
    );
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()) == (8)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assign_lists_2();
    object!(v1, (CxxVector<i32>), |v1| Constructor::construct((v1), ()));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (0_usize)));
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    assert!((!(CxxVector::empty((&mut v1).bind_lvalue_const()))));
    CxxVector::pop_back((&mut v1).bind_lvalue());
    assert!((CxxVector::empty((&mut v1).bind_lvalue_const())));
    let mut s1: usize = CxxVector::size((&mut v1).bind_lvalue_const());
    CxxVector::resize((&mut v1).bind_lvalue(), (100_usize));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).read()) == (0)));
    (*((CxxVector::element((&mut v1).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) = 40;
    (*((CxxVector::element((&mut v1).bind_lvalue(), (99_usize))).as_ptr() as *mut i32)) = 50;
    assert!(((CxxVector::element((&mut v1).bind_lvalue(), (0_usize)).read()) == (40)));
    assert!(((CxxVector::element((&mut v1).bind_lvalue(), (99_usize)).read()) == (50)));
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct((v2), ()));
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (0_usize)));
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut (3)).bind_rvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_4,
                    Constructor::construct(
                        (&raw mut __tmp_4),
                        ((temporary!(
                            __tmp_5,
                            (&raw mut __tmp_5).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (2_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (3)));
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_6,
                    Constructor::construct(
                        (&raw mut __tmp_6),
                        ((temporary!(
                            __tmp_7,
                            (&raw mut __tmp_7).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (100)).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_8: CxxVector<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_8,
                Constructor::construct((&raw mut __tmp_8), ((&mut v2).bind_lvalue_const(),))
            );
            copy_0(ParameterObject::bind(&mut __tmp_8))
        })
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (100)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (3)));
    let mut x: i32 = 7;
    {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (&raw mut __tmp_9),
                        ((temporary!(
                            __tmp_10,
                            Addition::addition(
                                (&raw mut __tmp_10),
                                (temporary!(
                                    __tmp_11,
                                    (&raw mut __tmp_11)
                                        .write(CxxVector::begin((&mut v2).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&mut (1_isize))
                                    .bind_parameter_object()
                                    .as_ptr()
                                    .bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut x).bind_lvalue_const(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (4_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (100)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (7)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (2)));
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_fill(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_12,
                    Constructor::construct(
                        (&raw mut __tmp_12),
                        ((temporary!(
                            __tmp_13,
                            (&raw mut __tmp_13).write(CxxVector::end((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (2_usize),
                (&mut (9)).bind_lvalue_const(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (6_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (4_usize)).read()) == (9)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (5_usize)).read()) == (9)));
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_list(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_14,
                    Constructor::construct(
                        (&raw mut __tmp_14),
                        ((temporary!(
                            __tmp_15,
                            Addition::addition(
                                (&raw mut __tmp_15),
                                (temporary!(
                                    __tmp_16,
                                    (&raw mut __tmp_16)
                                        .write(CxxVector::begin((&mut v2).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&mut (2_isize))
                                    .bind_parameter_object()
                                    .as_ptr()
                                    .bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (CxxInitializerList::new(
                    (&mut ([11, 12, 13]))
                        .bind_lvalue_const()
                        .as_const_ptr()
                        .cast::<i32>(),
                    3,
                )))
                    .bind_parameter_object(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (9_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (7)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (11)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (3_usize)).read()) == (12)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (4_usize)).read()) == (13)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (5_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (8_usize)).read()) == (9)));
    object!(src, (CxxVector<i32>), |src| Constructor::construct(
        (src),
        ((&mut (CxxInitializerList::new(
            (&mut ([21, 22,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_17,
                    Constructor::construct(
                        (&raw mut __tmp_17),
                        ((temporary!(
                            __tmp_18,
                            (&raw mut __tmp_18).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_19,
                    (&raw mut __tmp_19).write(CxxVector::begin((&mut src).bind_lvalue()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_20,
                    (&raw mut __tmp_20).write(CxxVector::end((&mut src).bind_lvalue()))
                ))
                .bind_parameter_object(),
            ));
        }
    };
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (11_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (21)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (22)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (100)));
    {
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_21,
                    Constructor::construct(
                        (&raw mut __tmp_21),
                        ((temporary!(
                            __tmp_22,
                            (&raw mut __tmp_22).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut v2).bind_lvalue(),
                (temporary!(
                    __tmp_23,
                    Constructor::construct(
                        (&raw mut __tmp_23),
                        ((temporary!(
                            __tmp_24,
                            (&raw mut __tmp_24).write(CxxVector::begin((&mut v2).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::erase(
                            (&mut v2).bind_lvalue(),
                            (temporary!(
                                __tmp_25,
                                Constructor::construct(
                                    (&raw mut __tmp_25),
                                    ((temporary!(
                                        __tmp_26,
                                        Addition::addition(
                                            (&raw mut __tmp_26),
                                            (temporary!(
                                                __tmp_27,
                                                (&raw mut __tmp_27).write(CxxVector::begin(
                                                    (&mut v2).bind_lvalue()
                                                ))
                                            ))
                                            .bind_lvalue_const(),
                                            (&mut (1_isize))
                                                .bind_parameter_object()
                                                .as_ptr()
                                                .bind_lvalue_const()
                                        )
                                    ))
                                    .bind_lvalue_const(),)
                                )
                            ))
                            .bind_parameter_object(),
                        ));
                    }
                };
            }
            i.prefix_inc();
        }
    }
    CxxVector::pop_back((&mut v2).bind_lvalue());
    CxxVector::pop_back((&mut v2).bind_lvalue());
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (0_usize)).read()) == (100)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (1_usize)).read()) == (2)));
    assert!(((CxxVector::element((&mut v2).bind_lvalue(), (2_usize)).read()) == (3)));
    let mut s2: usize = CxxVector::size((&mut v2).bind_lvalue_const());
    object!(v3, (CxxVector<i32>), |v3| Constructor::construct(
        (v3),
        ((100_usize), (&mut (1)).bind_lvalue_const())
    ));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v3).bind_lvalue(), (i as usize)).read()) == (1))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v4, (CxxVector<*mut i32>), |v4| Constructor::construct(
        (v4),
        ((100_usize),)
    ));
    assert!(((CxxVector::size((&mut v4).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v4).bind_lvalue_const()))) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v4).bind_lvalue(), (i as usize)).read()).is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v5, (CxxVector<*const i32>), |v5| Constructor::construct(
        (v5),
        ((100_usize),)
    ));
    assert!(((CxxVector::size((&mut v5).bind_lvalue_const())) == (100_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut v5).bind_lvalue_const()))) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v5).bind_lvalue(), (i as usize)).read()).is_null())
                );
            }
            i.prefix_inc();
        }
    }
    object!(v6, (CxxVector<f64>), |v6| Constructor::construct(
        (v6),
        ((s2), (&mut (2_f64)).bind_lvalue_const())
    ));
    assert!(((CxxVector::size((&mut v6).bind_lvalue_const())) == (s2)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(
                    ((CxxVector::element((&mut v6).bind_lvalue(), (i as usize)).read()) == (2_f64))
                );
            }
            i.prefix_inc();
        }
    }
    object!(v7, (CxxVector<CxxPair<*const i32, i32>>), |v7| {
        Constructor::construct((v7), ((200_usize),))
    });
    assert!(((CxxVector::size((&mut v7).bind_lvalue_const())) == (200_usize)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (200_u32)) {
            'for_body: {
                assert!((( ( ( * ((CxxVector::element((& mut v7 ).bind_lvalue(), (( i as usize ) )) ).as_ptr() as *mut CxxPair<*const i32, i32> ) ) . first ).is_null() ) && ( ( ( ( * ((CxxVector::element((& mut v7 ).bind_lvalue(), (( i as usize ) )) ).as_ptr() as *mut CxxPair<*const i32, i32> ) ) . second ) == ( 0 ) ) ) ));
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (CxxVector::data((&mut v6).bind_lvalue())).cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = CxxVector::data((&mut v3).bind_lvalue());
    assert!(((*p2) == (1)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).read()) == (1)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).read()) == (1)));
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).read()) == (99)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).read()) == (1)));
    p2.prefix_inc();
    (*p2) = 98;
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (0_usize)).read()) == (99)));
    assert!(((CxxVector::element((&mut v3).bind_lvalue(), (1_usize)).read()) == (98)));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (50_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (200_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (200_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    CxxVector::reserve((&mut v3).bind_lvalue(), (201_usize));
    assert!(((CxxVector::capacity((&mut v3).bind_lvalue_const())) == (201_usize)));
    assert!(((CxxVector::size((&mut v3).bind_lvalue_const())) == (100_usize)));
    assert!(((CxxVector::back((&mut v2).bind_lvalue()).read()) == (3)));
    assert!(((CxxVector::back((&mut v3).bind_lvalue()).read()) == (1)));
    assert!(((CxxVector::back((&mut v4).bind_lvalue()).read()).is_null()));
    assert!(((CxxVector::back((&mut v5).bind_lvalue()).read()).is_null()));
    assert!(((CxxVector::back((&mut v6).bind_lvalue()).read()) == (2_f64)));
    let mut ref0: LvalueRef<f64> = (CxxVector::back((&mut v6).bind_lvalue())).bind_lvalue();
    (*ref0) = 5_f64;
    assert!(((CxxVector::back((&mut v6).bind_lvalue()).read()) == (5_f64)));
    let mut x0: f64 = (CxxVector::back((&mut v6).bind_lvalue()).read());
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(((CxxVector::back((&mut v6).bind_lvalue()).read()) == (5_f64)));
    let mut idx: i32 = 0;
    assert!(((CxxVector::at((&mut v6).bind_lvalue(), (idx as usize)).read()) == (2_f64)));
    assert!(
        ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read()) == (5_f64))
    );
    let mut ref1: LvalueRef<f64> =
        (CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize)))).bind_lvalue();
    (*ref1) += 1.5_f64;
    assert!(
        ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read())
            == (6.5_f64))
    );
    let mut x1: f64 = (CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read());
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(
        ((CxxVector::at((&mut v6).bind_lvalue(), ((s2).wrapping_sub(1_usize))).read())
            == (6.5_f64))
    );
    assert!(
        ((((s1).wrapping_add(s2))
            .wrapping_add(((CxxVector::at((&mut v2).bind_lvalue(), (0_usize)).read()) as usize)))
            == (103_usize))
    );
    let mut a: S = S { x: 1 };
    let mut pa: *mut S = (&mut a as *mut S);
    object!(v8, (CxxVector<*const *mut S>), |v8| Constructor::construct(
        (v8),
        ()
    ));
    CxxVector::push_back_rvalue(
        (&mut v8).bind_lvalue(),
        (&mut ((&mut pa as *mut *mut S).cast_const())).bind_rvalue(),
    );
    assert!((((*(*(CxxVector::element((&mut v8).bind_lvalue(), (0_usize)).read()))).x) == (1)));
    let mut ppa: *mut *mut S = (&mut pa as *mut *mut S);
    object!(v9, (CxxVector<*mut *mut *mut S>), |v9| {
        Constructor::construct((v9), ())
    });
    CxxVector::push_back_rvalue(
        (&mut v9).bind_lvalue(),
        (&mut (&mut ppa as *mut *mut *mut S)).bind_rvalue(),
    );
    (*(*(*(CxxVector::element((&mut v9).bind_lvalue(), (0_usize)).read())))).x = 2;
    assert!(((a.x) == (2)));
    object!(v10, (CxxVector<i32>), |v10| Constructor::construct(
        (v10),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    object!(v11, (CxxVector<i32>), |v11| Constructor::construct(
        (v11),
        ((&mut (CxxInitializerList::new(
            (&mut ([4,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            1
        )))
            .bind_parameter_object(),)
    ));
    Swappable::swap((&mut v10).bind_lvalue(), (&mut v11).bind_lvalue());
    assert!(
        (((((CxxVector::size((&mut v10).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::element((&mut v10).bind_lvalue(), (0_usize)).read()) == (4)))
            && ((CxxVector::size((&mut v11).bind_lvalue_const())) == (3_usize)))
            && ((CxxVector::element((&mut v11).bind_lvalue(), (2_usize)).read()) == (3)))
    );
    object!(foo, Foo::constructor_1());
    CxxVector::push_back_rvalue((&mut foo.a).bind_lvalue(), (&mut (5)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut foo.b).bind_lvalue(), (&mut (6)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut foo.b).bind_lvalue(), (&mut (7)).bind_rvalue());
    Swappable::swap((&mut foo.a).bind_lvalue(), (&mut foo.b).bind_lvalue());
    assert!(
        ((((CxxVector::size((&mut foo.a).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut foo.a).bind_lvalue(), (1_usize)).read()) == (7)))
            && ((CxxVector::element((&mut foo.b).bind_lvalue(), (0_usize)).read()) == (5)))
    );
    exchange_1(
        <LvalueRef<CxxVector<i32>>>::bind(&mut foo.a),
        <LvalueRef<CxxVector<i32>>>::bind(&mut v10),
    );
    assert!(
        ((((CxxVector::size((&mut foo.a).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::element((&mut foo.a).bind_lvalue(), (0_usize)).read()) == (4)))
            && ((CxxVector::element((&mut v10).bind_lvalue(), (1_usize)).read()) == (7)))
    );
    object!(v12, (CxxVector<i32>), |v12| Constructor::construct(
        (v12),
        ()
    ));
    let mut moved: i32 = 5;
    CxxVector::push_back_rvalue(
        (&mut v12).bind_lvalue(),
        (((&mut moved).bind_lvalue()).as_ptr() as *mut i32).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((&mut v12).bind_lvalue(), (0_usize)).read()) == (5))
            && ((moved) == (5)))
    );
    object!(v13, (CxxVector<*mut i32>), |v13| Constructor::construct(
        (v13),
        ()
    ));
    let mut moved_ptr: *mut i32 = (&mut moved as *mut i32);
    CxxVector::push_back_rvalue(
        (&mut v13).bind_lvalue(),
        (((&mut moved_ptr).bind_lvalue()).as_ptr() as *mut *mut i32).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((&mut v13).bind_lvalue(), (0_usize)).read())
            == (&mut moved as *mut i32))
            && ((moved_ptr) == (&mut moved as *mut i32)))
    );
    object!(v14, (CxxVector<i32>), |v14| Constructor::construct(
        (v14),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    (*((CxxVector::at((&mut v14).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) =
        ((CxxVector::at((&mut v14).bind_lvalue(), (1_usize)).read())
            + (CxxVector::back((&mut v14).bind_lvalue()).read()));
    (*((CxxVector::front((&mut v14).bind_lvalue())).as_ptr() as *mut i32)) += 1;
    assert!(
        (((CxxVector::element((&mut v14).bind_lvalue(), (0_usize)).read()) == (6))
            && ((CxxVector::at((&mut v14).bind_lvalue(), (2_usize)).read()) == (3)))
    );
    object!(v15, (CxxVector<i32>), |v15| Constructor::construct(
        (v15),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    let mut front: LvalueRef<i32> = (CxxVector::front((&mut v15).bind_lvalue())).bind_lvalue();
    (*front) += 1;
    let mut vp: *mut CxxVector<i32> = (&mut v15 as *mut CxxVector<i32>);
    (*((CxxVector::back((vp).bind_lvalue())).as_ptr() as *mut i32)) =
        (CxxVector::at((vp).bind_lvalue(), (0_usize)).read());
    let mut last: *mut i32 = ((CxxVector::back((vp).bind_lvalue())).as_ptr() as *mut i32);
    (*last) += 1;
    assert!(
        (((CxxVector::element((&mut v15).bind_lvalue(), (0_usize)).read()) == (2))
            && ((CxxVector::element((&mut v15).bind_lvalue(), (2_usize)).read()) == (3)))
    );
    object!(v16, (CxxVector<i32>), |v16| Constructor::construct(
        (v16),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3, 4, 5, 6, 7, 8,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            8
        )))
            .bind_parameter_object(),)
    ));
    object!(after_v16, (CxxVector<i32>), |after_v16| {
        Constructor::construct(
            (after_v16),
            ((&mut (CxxInitializerList::new(
                (&mut ([0]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                1,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(inserted, (RandomAccessIterator<i32>), |inserted| {
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (inserted).write(CxxVector::insert_rvalue(
            (&mut v16).bind_lvalue(),
            (temporary!(
                __tmp_28,
                Constructor::construct(
                    (&raw mut __tmp_28),
                    ((temporary!(
                        __tmp_29,
                        Addition::addition(
                            (&raw mut __tmp_29),
                            (temporary!(
                                __tmp_30,
                                (&raw mut __tmp_30)
                                    .write(CxxVector::begin((&mut v16).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            (&mut (1_isize))
                                .bind_parameter_object()
                                .as_ptr()
                                .bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (7)).bind_rvalue(),
        ))
    });
    (*((Indirection::indirection((&mut inserted).bind_lvalue_const())).as_ptr() as *mut i32)) += 1;
    let mut nine: i32 = 9;
    object!(
        inserted_copy,
        (RandomAccessIterator<i32>),
        |inserted_copy| {
            temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            (inserted_copy).write(CxxVector::insert(
                (&mut v16).bind_lvalue(),
                (temporary!(
                    __tmp_31,
                    Constructor::construct(
                        (&raw mut __tmp_31),
                        ((temporary!(
                            __tmp_32,
                            (&raw mut __tmp_32).write(CxxVector::begin((&mut v16).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut nine).bind_lvalue_const(),
            ))
        }
    );
    (*((Indirection::indirection((&mut inserted_copy).bind_lvalue_const())).as_ptr()
        as *mut i32)) += 1;
    assert!(
        ((((CxxVector::element((&mut v16).bind_lvalue(), (0_usize)).read()) == (10))
            && ((CxxVector::element((&mut v16).bind_lvalue(), (2_usize)).read()) == (8)))
            && ((CxxVector::element((&mut after_v16).bind_lvalue(), (0_usize)).read()) == (0)))
    );
    {
        let mut ints: [i32; 3] = [1, 2, 3];
        object!(longs, (CxxVector<i64>), |longs| Constructor::construct(
            (longs),
            ((&mut (CxxInitializerList::new(
                (&mut ([10_i64, 20_i64,]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i64>(),
                2
            )))
                .bind_parameter_object(),)
        ));
        object!(pos, (RandomAccessIterator<i64>), |pos| {
            temporary!(__tmp_35: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_33: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            (pos).write(CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_33,
                    Constructor::construct(
                        (&raw mut __tmp_33),
                        ((temporary!(
                            __tmp_34,
                            Addition::addition(
                                (&raw mut __tmp_34),
                                (temporary!(
                                    __tmp_35,
                                    (&raw mut __tmp_35)
                                        .write(CxxVector::begin((&mut longs).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),
                                (&mut (1_isize))
                                    .bind_parameter_object()
                                    .as_ptr()
                                    .bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                (&mut (ints.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
            ))
        });
        assert!(
            (((((CxxVector::size((&mut longs).bind_lvalue_const())) == (5_usize))
                && ((Indirection::indirection((&mut pos).bind_lvalue_const()).read())
                    == (1_i64)))
                && ((CxxVector::element((&mut longs).bind_lvalue(), (3_usize)).read())
                    == (3_i64)))
                && ((CxxVector::element((&mut longs).bind_lvalue(), (4_usize)).read())
                    == (20_i64)))
        );
        object!(more, (CxxVector<i32>), |more| Constructor::construct(
            (more),
            ((&mut (CxxInitializerList::new(
                (&mut ([4, 5,]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                2
            )))
                .bind_parameter_object(),)
        ));
        {
            temporary!(__tmp_37: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut longs).bind_lvalue(),
                    (temporary!(
                        __tmp_36,
                        Constructor::construct(
                            (&raw mut __tmp_36),
                            ((temporary!(
                                __tmp_37,
                                (&raw mut __tmp_37)
                                    .write(CxxVector::end((&mut longs).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_38,
                        (&raw mut __tmp_38).write(CxxVector::begin((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_39,
                        (&raw mut __tmp_39).write(CxxVector::end((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                ));
            }
        };
        assert!(
            (((CxxVector::size((&mut longs).bind_lvalue_const())) == (7_usize))
                && ((CxxVector::element((&mut longs).bind_lvalue(), (6_usize)).read()) == (5_i64)))
        );
        object!(doubles, (CxxVector<f64>), |doubles| Constructor::construct(
            (doubles),
            ()
        ));
        {
            temporary!(__tmp_41: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
            temporary!(__tmp_40: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut doubles).bind_lvalue(),
                    (temporary!(
                        __tmp_40,
                        Constructor::construct(
                            (&raw mut __tmp_40),
                            ((temporary!(
                                __tmp_41,
                                (&raw mut __tmp_41)
                                    .write(CxxVector::begin((&mut doubles).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                    (&mut (ints.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
                ));
            }
        };
        assert!(
            (((CxxVector::size((&mut doubles).bind_lvalue_const())) == (2_usize))
                && ((CxxVector::element((&mut doubles).bind_lvalue(), (1_usize)).read())
                    == (2_f64)))
        );
        object!(wrapped, (CxxVector<Wrapped>), |wrapped| {
            Constructor::construct((wrapped), ())
        });
        {
            temporary!(__tmp_43: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init());
            temporary!(__tmp_42: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Wrapped> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut wrapped).bind_lvalue(),
                    (temporary!(
                        __tmp_42,
                        Constructor::construct(
                            (&raw mut __tmp_42),
                            ((temporary!(
                                __tmp_43,
                                (&raw mut __tmp_43)
                                    .write(CxxVector::begin((&mut wrapped).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (&mut (ints.as_mut_ptr())).bind_parameter_object(),
                    (&mut (ints.as_mut_ptr().offset((3) as isize))).bind_parameter_object(),
                ));
            }
        };
        assert!(
            (((CxxVector::size((&mut wrapped).bind_lvalue_const())) == (3_usize))
                && (((*((CxxVector::element((&mut wrapped).bind_lvalue(), (2_usize))).as_ptr()
                    as *mut Wrapped))
                    .v)
                    == (3)))
        );
        object!(same, (CxxVector<i32>), |same| Constructor::construct(
            (same),
            ((&mut (CxxInitializerList::new(
                (&mut ([7,]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                1
            )))
                .bind_parameter_object(),)
        ));
        {
            temporary!(__tmp_45: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::insert_iterators(
                    (&mut same).bind_lvalue(),
                    (temporary!(
                        __tmp_44,
                        Constructor::construct(
                            (&raw mut __tmp_44),
                            ((temporary!(
                                __tmp_45,
                                (&raw mut __tmp_45)
                                    .write(CxxVector::begin((&mut same).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_46,
                        (&raw mut __tmp_46).write(CxxVector::begin((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_47,
                        (&raw mut __tmp_47).write(CxxVector::end((&mut more).bind_lvalue()))
                    ))
                    .bind_parameter_object(),
                ));
            }
        };
        assert!(
            ((((CxxVector::size((&mut same).bind_lvalue_const())) == (3_usize))
                && ((CxxVector::element((&mut same).bind_lvalue(), (0_usize)).read()) == (4)))
                && ((CxxVector::element((&mut same).bind_lvalue(), (2_usize)).read()) == (7)))
        );
    }
    return 0;
}
impl IsNothrowMoveConstructible for Wrapped {
    type Type = TrueType;
}
impl IsCopyConstructible for Wrapped {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<i32>,)> for Wrapped {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<i32>,)) {
        let (mut args,) = __args;
        Wrapped::constructor_1(__return, (*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Wrapped {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

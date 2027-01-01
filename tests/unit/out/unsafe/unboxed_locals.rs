#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn set_0(mut p: *mut i32, mut v: i32) {
    (*p) = v;
}
pub unsafe fn inc_1(mut r: LvalueRef<i32>) {
    (*r).prefix_inc();
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn total_2(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let mut s: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin_const(
                (v.as_ptr() as *const CxxVector<i32>).bind_lvalue_const()
            )));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end_const(
                (v.as_ptr() as *const CxxVector<i32>).bind_lvalue_const()
            )));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (Indirection::indirection((&mut __begin1).bind_lvalue_const()).read());
            s += x;
        }
    }
    return s;
}
pub unsafe fn sum_3(mut arr: *const i32, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                s += (*arr.offset((i) as isize));
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub unsafe fn countdown_4(mut n: i32, mut step: i32) -> i32 {
    let mut steps: i32 = 0;
    'loop_: while ((n) > (0)) {
        n -= step;
        steps.postfix_inc();
    }
    return steps;
}
pub unsafe trait Shape {
    unsafe fn scale(&mut self, factor: i32) -> i32;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct Square {
    pub side: i32,
}
impl Square {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).side).write(2);
    }
}
pub static mut destroyed_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Digit {
    pub value: i32,
}
impl Digit {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Digit>>) {
        (&raw mut (*this).value).write((*o).value);
    }
}
impl Destructible for Digit {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Digit);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_5)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_5)) * (10))
                + ((*this).value));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Position {
    pub in_: *const CxxVector<Position>,
    pub index: i32,
}
impl Position {
    pub unsafe fn constructor_1(this: *mut Self, mut v: *const CxxVector<Position>) {
        (&raw mut (*this).in_).write(v);
        (&raw mut (*this).index).write(-1_i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Position>>) {
        (&raw mut (*this).in_).write((*o).in_);
        (&raw mut (*this).index).write(((CxxVector::size(((*o).in_).bind_lvalue_const())) as i32));
    }
}
pub unsafe fn local_vectors_6(mut first: bool) {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut (((CxxVector::size((&mut v).bind_lvalue_const())) as i32) + (1))).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v).bind_lvalue(),
        (&mut ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read())
            + (CxxVector::back((&mut v).bind_lvalue()).read())))
            .bind_rvalue(),
    );
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        ((CxxVector::size((&mut v).bind_lvalue_const())).wrapping_mul(2_usize)),
        ((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr() as *mut i32)
            .bind_lvalue_const(),
    );
    assert!(
        (((((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (2)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (2)))
    );
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            ((CxxVector::element(
                (&mut v).bind_lvalue(),
                ({
                    CxxVector::push_back_rvalue(
                        (&mut v).bind_lvalue(),
                        (temporary!(__tmp_0 = 5)).bind_rvalue(),
                    );
                    4
                } as usize)
            )
            .read())
                == (5))
        )
    };
    assert!(
        (((CxxVector::at(
            (&mut v).bind_lvalue(),
            ({
                CxxVector::pop_back((&mut v).bind_lvalue());
                1
            } as usize)
        )
        .read())
            == (2))
            && ((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize)))
    );
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::resize(
            (&mut v).bind_lvalue(),
            ((match (
                <LvalueRef<Const<RandomAccessIterator<i32>>>>::bind(
                    (temporary!(__tmp_2, {
                        let __it = (temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::begin((&mut v).bind_lvalue()))
                        ))
                        .bind_parameter_object()
                        .as_ptr();
                        let __last = (temporary!(
                            __tmp_4,
                            (&raw mut __tmp_4).write(CxxVector::end((&mut v).bind_lvalue()))
                        ))
                        .bind_parameter_object()
                        .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_2), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct((&raw mut __tmp_2), (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_2).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_2).bind_lvalue(),
                                    );
                                    <i32 as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_2).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_2).bind_lvalue());
                        }
                    }) as *const RandomAccessIterator<i32>),
                ),
                <LvalueRef<Const<RandomAccessIterator<i32>>>>::bind(
                    (temporary!(
                        __tmp_6,
                        (&raw mut __tmp_6).write(CxxVector::begin((&mut v).bind_lvalue()))
                    ) as *const RandomAccessIterator<i32>),
                ),
            ) {
                (__tmp_1, __tmp_5) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_1.as_ptr() as *const RandomAccessIterator<i32>).bind_lvalue_const(),
                        (__tmp_5.as_ptr() as *const RandomAccessIterator<i32>).bind_lvalue_const(),
                    );
                    __r
                }
            }) as usize),
        )
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (1)))
            && ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (2)))
    );
    let mut array: [i32; 3] = [1, 2, 3];
    object!(range, (CxxVector<i32>), |range| {
        temporary!(__tmp_7: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((range), ());
            let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end((range).bind_lvalue());
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (range).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_7 = array.as_mut_ptr())).bind_parameter_object(),
                (temporary!(__tmp_8 = array.as_mut_ptr().offset((3) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    let mut sum: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&mut range).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&mut range).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: LvalueRef<i32> = <LvalueRef<i32>>::bind(
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32)),
            );
            (*x) *= 2;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&mut range).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&mut range).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (Indirection::indirection((&mut __begin1).bind_lvalue_const()).read());
            sum += x;
        }
    }
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it)
            .write(CxxVector::begin((&mut range).bind_lvalue())));
        'loop_: while {
            temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            NotEqualComparable::is_not_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (&raw mut __tmp_9).write(CxxVector::end((&mut range).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                sum += (Indirection::indirection((&mut it).bind_lvalue_const()).read());
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue());
        }
    }
    assert!(((sum) == (24)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                object!(loop_, (CxxVector<i32>), |loop_| Constructor::construct(
                    (loop_),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([i,]))
                            .bind_lvalue_const()
                            .as_const_ptr()
                            .cast::<i32>(),
                        1
                    )))
                        .bind_parameter_object(),)
                ));
                if ((i) == (1)) {
                    break 'for_body;
                }
                CxxVector::push_back((&mut loop_).bind_lvalue(), (&mut i).bind_lvalue_const());
                assert!(
                    (((CxxVector::size((&mut loop_).bind_lvalue_const())) == (2_usize))
                        && ((CxxVector::element((&mut loop_).bind_lvalue(), (1_usize)).read())
                            == (i)))
                );
            }
            i.prefix_inc();
        }
    }
    object!(erased, (CxxVector<i32>), |erased| Constructor::construct(
        (erased),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::erase(
                (&mut erased).bind_lvalue(),
                (temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (&raw mut __tmp_10),
                        ((temporary!(
                            __tmp_11,
                            (&raw mut __tmp_11)
                                .write(CxxVector::begin((&mut erased).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut erased).bind_lvalue(),
                (temporary!(
                    __tmp_12,
                    Constructor::construct(
                        (&raw mut __tmp_12),
                        ((temporary!(
                            __tmp_13,
                            (&raw mut __tmp_13).write(CxxVector::end((&mut erased).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut ((CxxVector::size((&mut erased).bind_lvalue_const())) as i32)).bind_rvalue(),
            ));
        }
    };
    assert!(
        ((((CxxVector::size((&mut erased).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut erased).bind_lvalue(), (0_usize)).read()) == (2)))
            && ((CxxVector::element((&mut erased).bind_lvalue(), (2_usize)).read()) == (2)))
    );
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        ((2_usize), (&mut (1)).bind_lvalue_const())
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        ((2_usize), (&mut (5)).bind_lvalue_const())
    ));
    (*((CxxVector::at(
        (if first {
            (&mut a as *mut CxxVector<i32>)
        } else {
            (&mut b as *mut CxxVector<i32>)
        })
        .bind_lvalue(),
        (0_usize),
    ))
    .as_ptr() as *mut i32))
        .postfix_inc();
    CxxVector::push_back_rvalue(
        (if first {
            (&mut a as *mut CxxVector<i32>)
        } else {
            (&mut b as *mut CxxVector<i32>)
        })
        .bind_lvalue(),
        (&mut (1)).bind_rvalue(),
    );
    assert!(
        (((CxxVector::size((&mut a).bind_lvalue_const()))
            == ((if first { 3 } else { 2 }) as usize))
            && ((CxxVector::element((&mut b).bind_lvalue(), (0_usize)).read())
                == (if first { 5 } else { 6 })))
    );
    object!(captured, (CxxVector<i32>), |captured| {
        Constructor::construct((captured), ())
    });
    let mut add: FnPtr<fn(i32)> = lambda!(
        {
            let captured: LvalueRef<CxxVector<i32>> =
                <LvalueRef<CxxVector<i32>>>::bind(&mut captured);
        },
        |mut x: i32| {
            CxxVector::push_back(
                (captured.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
                (&mut x).bind_lvalue_const(),
            );
        }
    );
    add.call(3);
    assert!(((CxxVector::back((&mut captured).bind_lvalue()).read()) == (3)));
}
pub unsafe fn destroys_elements_7() {
    object!(boxed, (CxxVector<Digit>), |boxed| Constructor::construct(
        (boxed),
        ()
    ));
    CxxVector::reserve((&mut boxed).bind_lvalue(), (3_usize));
    CxxVector::emplace_back(
        (&mut boxed).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (1)),),
    );
    CxxVector::emplace_back(
        (&mut boxed).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (2)),),
    );
    CxxVector::emplace_back(
        (&mut boxed).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            &mut (((CxxVector::size((&mut boxed).bind_lvalue_const())) as i32) + (3)),
        ),),
    );
    object!(unboxed, (CxxVector<Digit>), |unboxed| {
        Constructor::construct((unboxed), ())
    });
    CxxVector::reserve((&mut unboxed).bind_lvalue(), (1_usize));
    CxxVector::emplace_back(
        (&mut unboxed).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (7)),),
    );
}
pub unsafe fn copies_while_pushing_8() {
    object!(v, (CxxVector<Position>), |v| Constructor::construct(
        (v),
        ()
    ));
    CxxVector::reserve((&mut v).bind_lvalue(), (2_usize));
    object!(
        p,
        Position::constructor_1((&mut v as *mut CxxVector<Position>).cast_const())
    );
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut p).bind_lvalue_const());
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut p).bind_lvalue_const());
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Position))
            .index)
            == (0))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Position))
                .index)
                == (1)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut plain: i32 = 1;
    plain += 2;
    plain.postfix_inc();
    assert!(((plain) == (4)));
    let mut typed: i32 = ((plain) + (1));
    assert!(((typed) == (5)));
    let mut addr: i32 = 0;
    set_0((&mut addr as *mut i32), 5);
    assert!(((addr) == (5)));
    let mut ref_: i32 = 1;
    inc_1(<LvalueRef<i32>>::bind(&mut ref_));
    let mut alias: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut ref_);
    (*alias).postfix_inc();
    assert!(((ref_) == (3)));
    let mut captured: i32 = 7;
    let mut get: FnPtr<fn() -> i32> = lambda!(
        {
            let captured: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut captured);
        },
        || -> i32 {
            return (*captured);
        }
    );
    captured = 8;
    assert!(((get.call()) == (8)));
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    arr[(0) as usize] = ((arr[(3) as usize]) * (2));
    arr[(1) as usize].postfix_inc();
    assert!((((arr[(0) as usize]) + (arr[(1) as usize])) == (11)));
    let mut elem: [i32; 2] = [0, 0];
    set_0((&mut elem[(1) as usize] as *mut i32), 6);
    assert!(((elem[(1) as usize]) == (6)));
    let mut decayed: [i32; 3] = [1, 2, 3];
    assert!(((sum_3((decayed.as_mut_ptr()).cast_const(), 3,)) == (6)));
    let mut elem_ref: [i32; 2] = [1, 1];
    inc_1(<LvalueRef<i32>>::bind(&mut elem_ref[(0) as usize]));
    assert!(((elem_ref[(0) as usize]) == (2)));
    let mut p: *mut i32 = (&mut addr as *mut i32);
    p = (&mut elem[(0) as usize] as *mut i32);
    (*p) = 9;
    assert!(((elem[(0) as usize]) == (9)));
    let mut str: [libc::c_char; 8] = std::mem::transmute(*b"abc\0\0\0\0\0");
    str[(0) as usize] = ('x' as libc::c_char);
    assert!(
        (((str[(0) as usize] as i32) == (('x' as libc::c_char) as i32))
            && ((str[(3) as usize] as i32) == (('\0' as libc::c_char) as i32)))
    );
    let mut zeros: [f64; 16] = [0_f64; 16];
    zeros[(15) as usize] = 1.5_f64;
    assert!((((zeros[(0) as usize]) == (0_f64)) && ((zeros[(15) as usize]) == (1.5_f64))));
    assert!(((countdown_4(10, 1,)) == (10)));
    assert!(((countdown_4(10, 3,)) == (4)));
    let mut init: i32 = 3;
    let mut pair: Pair = Pair {
        first: init,
        second: ((init) + (1)),
    };
    let mut heap: *mut Pair = (Box::leak(Box::new(Pair {
        first: init,
        second: init,
    })) as *mut Pair);
    assert!((((pair.second) == (4)) && (((*heap).first) == (3))));
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::construct(
        (vec_),
        ((3_usize), (&mut (1)).bind_lvalue_const())
    ));
    let mut four: i32 = 4;
    CxxVector::push_back((&mut vec_).bind_lvalue(), (&mut four).bind_lvalue_const());
    (*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) =
        ((CxxVector::element((&mut vec_).bind_lvalue(), (3_usize)).read()) + (1));
    (*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize))).as_ptr() as *mut i32))
        .postfix_inc();
    assert!(
        ((((CxxVector::size((&mut vec_).bind_lvalue_const())) == (4_usize))
            && ((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize)).read()) == (5)))
            && ((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize)).read()) == (2)))
    );
    let mut high: i32 = 3;
    let mut low: i32 = {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        (*{
            temporary!(__tmp_14 = 2);
            (({
                let __a = (&mut high).bind_lvalue_const().as_const_ptr();
                let __b = (&mut __tmp_14).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const i32)
        })
    };
    assert!(((low) == (2)));
    object!(by_ref, (CxxVector<i32>), |by_ref| Constructor::construct(
        (by_ref),
        ((2_usize), (&mut (3)).bind_lvalue_const())
    ));
    assert!(((total_2(<LvalueRef<Const<CxxVector<i32>>>>::bind(&by_ref),)) == (6)));
    object!(elem_ptr, (CxxVector<i32>), |elem_ptr| {
        Constructor::construct((elem_ptr), ((2_usize), (&mut (0)).bind_lvalue_const()))
    });
    set_0(
        (&mut (*((CxxVector::element((&mut elem_ptr).bind_lvalue(), (1_usize))).as_ptr()
            as *mut i32)) as *mut i32),
        7,
    );
    assert!(((CxxVector::element((&mut elem_ptr).bind_lvalue(), (1_usize)).read()) == (7)));
    object!(data, (CxxVector<i32>), |data| Constructor::construct(
        (data),
        ((2_usize), (&mut (0)).bind_lvalue_const())
    ));
    set_0(CxxVector::data((&mut data).bind_lvalue()), 8);
    assert!(((CxxVector::element((&mut data).bind_lvalue(), (0_usize)).read()) == (8)));
    local_vectors_6(true);
    local_vectors_6(false);
    destroys_elements_7();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_5)) == (7125)));
    copies_while_pushing_8();
    object!(square, Square::constructor_1());
    let mut shape: *mut dyn Shape = (&mut square as *mut Square);
    assert!((((*shape).scale(3,)) == (6)));
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Digit {
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<Self>>,
        mut p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (mut args,) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Digit::constructor_1(__p, (*args));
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
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Digit::constructor_2(__return, (args.as_ptr() as *mut Self).bind_lvalue_const());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Digit {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Digit::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Position {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Position::constructor_2(__return, (args.as_ptr() as *mut Self).bind_lvalue_const());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Position {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Position::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
unsafe impl Shape for Square {
    unsafe fn scale(&mut self, factor: i32) -> i32 {
        return ((factor) * (self.side));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_5);
}

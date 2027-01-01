// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1: DefaultConstructible, const T2: usize>() -> CxxArray<T1, T2> {
    CxxArray {
        elems: std::array::from_fn::<_, T2, _>(|_| <T1>::default_constructed()),
    }
}

fn t2() -> usize {
    0_usize
}

fn t3<T1>() -> T1 {
    unimplemented!()
}

fn t4<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t5<T1>() -> *const T1 {
    ::std::ptr::null()
}

fn t6<T2>() -> T2 {
    unimplemented!()
}

fn f1<T1, const T2: usize>(a0: LvalueRef<Const<CxxArray<T1, T2>>>) -> *const T1 {
    a0.as_const_ptr().cast::<T1>()
}

fn f2<T1, const T2: usize>(a0: LvalueRef<Const<CxxArray<T1, T2>>>) -> usize {
    T2
}

fn f3<T1, const T2: usize>(a0: LvalueRef<CxxArray<T1, T2>>) -> *mut T1 {
    a0.as_ptr().cast::<T1>()
}

unsafe fn f4<T1: MoveConstructible, const T2: usize>(
    ret: *mut CxxArray<T1, T2>,
    a0: RvalueRef<CxxArray<T1, T2>>,
) {
    let __from = a0.as_ptr();
    for __i in 0..T2 {
        Constructor::construct(
            &raw mut (*ret).elems[__i],
            ((&raw mut (*__from).elems[__i]).bind_rvalue(),),
        );
    }
}

unsafe fn f5<T1: MoveAssignable, const T2: usize>(
    a0: LvalueRef<CxxArray<T1, T2>>,
    a1: RvalueRef<CxxArray<T1, T2>>,
) -> LvalueRef<CxxArray<T1, T2>> {
    let __to = a0.as_ptr();
    let __from = a1.as_ptr();
    for __i in 0..T2 {
        MoveAssignable::move_assign(
            (&raw mut (*__to).elems[__i]).bind_lvalue(),
            (&raw mut (*__from).elems[__i]).bind_rvalue(),
        );
    }
    a0
}

unsafe fn f6<T1: CopyConstructible, const T2: usize>(
    ret: *mut CxxArray<T1, T2>,
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f7<T1: CopyAssignable, const T2: usize>(
    a0: LvalueRef<CxxArray<T1, T2>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> LvalueRef<CxxArray<T1, T2>> {
    let __to = a0.as_ptr();
    let __from = a1.as_const_ptr();
    for __i in 0..T2 {
        CopyAssignable::copy_assign(
            (&raw mut (*__to).elems[__i]).bind_lvalue(),
            (&raw const (*__from).elems[__i]).bind_lvalue_const(),
        );
    }
    a0
}

unsafe fn f8<T1, const T2: usize>(a0: RvalueRef<[T1; T2]>) -> CxxArray<T1, T2> {
    CxxArray {
        elems: a0.as_ptr().read(),
    }
}

unsafe fn f9<const T1: usize, T2, const T3: usize>(
    a0: LvalueRef<CxxArray<T2, T3>>,
) -> LvalueRef<T2> {
    (&raw mut (*a0.as_ptr()).elems[T1]).bind_lvalue()
}

unsafe fn f10<const T1: usize, T2, const T3: usize>(
    a0: LvalueRef<Const<CxxArray<T2, T3>>>,
) -> LvalueRef<Const<T2>> {
    (&raw const (*a0.as_const_ptr()).elems[T1]).bind_lvalue_const()
}

unsafe fn f11<const T1: usize, T2, const T3: usize>(
    a0: RvalueRef<CxxArray<T2, T3>>,
) -> RvalueRef<T2> {
    (&raw mut (*a0.as_ptr()).elems[T1]).bind_rvalue()
}

unsafe fn f12<const T1: usize, T2, const T3: usize>(
    a0: RvalueRef<Const<CxxArray<T2, T3>>>,
) -> RvalueRef<Const<T2>> {
    (&raw const (*a0.as_const_ptr()).elems[T1]).bind_rvalue_const()
}

unsafe fn f13<T1: DefaultConstructible, const T2: usize>(ret: *mut CxxArray<T1, T2>) {
    Constructor::construct(ret, ())
}

unsafe fn f14<T1, const T2: usize>(a0: LvalueRef<CxxArray<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    (&raw mut (*a0.as_ptr()).elems[a1]).bind_lvalue()
}

unsafe fn f15<T1, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: usize,
) -> LvalueRef<Const<T1>> {
    (&raw const (*a0.as_const_ptr()).elems[a1]).bind_lvalue_const()
}

unsafe fn f16<T1: Cpp17EqualityComparable, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f17<T1: Cpp17EqualityComparable, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

unsafe fn f20<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(array_three_way(a0, a1))
}

unsafe fn f21<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gt(array_three_way(a0, a1))
}

unsafe fn f22<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lteq(array_three_way(a0, a1))
}

unsafe fn f23<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gteq(array_three_way(a0, a1))
}

unsafe fn f24<T1: LessThanComparable + IsThreeWayComparable, const T2: usize>(
    ret: *mut SynthThreeWayResult<T1>,
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) where
    T1::Type: SynthThreeWay<T1>,
{
    ret.write(array_three_way(a0, a1))
}

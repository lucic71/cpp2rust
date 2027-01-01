// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: DefaultConstructible + ZeroInitialization, const T2: usize>() -> CxxArray<T1, T2> {
    CxxArray {
        elems: Box::<[T1]>::from(std::array::from_fn::<_, T2, _>(|_| {
            <T1>::default_constructed()
        })),
    }
}

fn t4<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t5<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: ByteRepr, const T2: usize>(a0: LvalueRef<Const<CxxArray<T1, T2>>>) -> Ptr<T1> {
    CxxArray::data(&a0.as_pointer())
}

fn f2<T1: ByteRepr, const T2: usize>(a0: LvalueRef<Const<CxxArray<T1, T2>>>) -> usize {
    T2
}

fn f3<T1: ByteRepr, const T2: usize>(a0: LvalueRef<CxxArray<T1, T2>>) -> Ptr<T1> {
    CxxArray::data(&a0.as_pointer())
}

fn f4<T1: ZeroInitialization + MoveConstructible + ByteRepr, const T2: usize>(
    ret: Ptr<CxxArray<T1, T2>>,
    a0: RvalueRef<CxxArray<T1, T2>>,
) {
    ret.write(ZeroInitialization::zero_init());
    let __p: Ptr<T1> = CxxArray::data(&ret);
    let __from: Ptr<T1> = CxxArray::data(&a0.as_pointer());
    for __i in 0..T2 {
        Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_rvalue(),));
    }
}

fn f5<T1: MoveAssignable + ByteRepr, const T2: usize>(
    a0: LvalueRef<CxxArray<T1, T2>>,
    a1: RvalueRef<CxxArray<T1, T2>>,
) -> LvalueRef<CxxArray<T1, T2>> {
    let __to: Ptr<T1> = CxxArray::data(&a0.as_pointer());
    let __from: Ptr<T1> = CxxArray::data(&a1.as_pointer());
    for __i in 0..T2 {
        MoveAssignable::move_assign(
            __to.offset(__i).bind_lvalue(),
            __from.offset(__i).bind_rvalue(),
        );
    }
    a0
}

fn f6<T1: ZeroInitialization + CopyConstructible + ByteRepr, const T2: usize>(
    ret: Ptr<CxxArray<T1, T2>>,
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
) {
    ret.write(ZeroInitialization::zero_init());
    let __p: Ptr<T1> = CxxArray::data(&ret);
    let __from: Ptr<T1> = CxxArray::data(&a0.as_pointer());
    for __i in 0..T2 {
        Constructor::construct(__p.offset(__i), (__from.offset(__i).bind_lvalue_const(),));
    }
}

fn f7<T1: CopyAssignable + ByteRepr, const T2: usize>(
    a0: LvalueRef<CxxArray<T1, T2>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> LvalueRef<CxxArray<T1, T2>> {
    let __to: Ptr<T1> = CxxArray::data(&a0.as_pointer());
    let __from: Ptr<T1> = CxxArray::data(&a1.as_pointer());
    for __i in 0..T2 {
        CopyAssignable::copy_assign(
            __to.offset(__i).bind_lvalue(),
            __from.offset(__i).bind_lvalue_const(),
        );
    }
    a0
}

fn f8<T1: ByteRepr, const T2: usize>(a0: RvalueRef<Box<[T1]>>) -> CxxArray<T1, T2> {
    CxxArray {
        elems: a0.as_pointer().with_mut(std::mem::take),
    }
}

fn f9<const T1: usize, T2: ByteRepr, const T3: usize>(
    a0: LvalueRef<CxxArray<T2, T3>>,
) -> LvalueRef<T2> {
    CxxArray::data(&a0.as_pointer()).offset(T1).bind_lvalue()
}

fn f10<const T1: usize, T2: ByteRepr, const T3: usize>(
    a0: LvalueRef<Const<CxxArray<T2, T3>>>,
) -> LvalueRef<Const<T2>> {
    CxxArray::data(&a0.as_pointer())
        .offset(T1)
        .bind_lvalue_const()
}

fn f11<const T1: usize, T2: ByteRepr, const T3: usize>(
    a0: RvalueRef<CxxArray<T2, T3>>,
) -> RvalueRef<T2> {
    CxxArray::data(&a0.as_pointer()).offset(T1).bind_rvalue()
}

fn f12<const T1: usize, T2: ByteRepr, const T3: usize>(
    a0: RvalueRef<Const<CxxArray<T2, T3>>>,
) -> RvalueRef<Const<T2>> {
    CxxArray::data(&a0.as_pointer())
        .offset(T1)
        .bind_rvalue_const()
}

fn f13<T1: DefaultConstructible + ZeroInitialization + ByteRepr, const T2: usize>(
    ret: Ptr<CxxArray<T1, T2>>,
) {
    ret.write(ZeroInitialization::zero_init());
    Constructor::construct(ret, ())
}

fn f14<T1: ByteRepr, const T2: usize>(a0: LvalueRef<CxxArray<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    CxxArray::data(&a0.as_pointer()).offset(a1).bind_lvalue()
}

fn f15<T1: ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: usize,
) -> LvalueRef<Const<T1>> {
    CxxArray::data(&a0.as_pointer())
        .offset(a1)
        .bind_lvalue_const()
}

fn f16<T1: Cpp17EqualityComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

fn f17<T1: Cpp17EqualityComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

fn f20<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(array_three_way(a0, a1))
}

fn f21<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gt(array_three_way(a0, a1))
}

fn f22<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lteq(array_three_way(a0, a1))
}

fn f23<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gteq(array_three_way(a0, a1))
}

fn f24<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    ret: Ptr<SynthThreeWayResult<T1>>,
    a0: LvalueRef<Const<CxxArray<T1, T2>>>,
    a1: LvalueRef<Const<CxxArray<T1, T2>>>,
) where
    T1::Type: SynthThreeWay<T1>,
    SynthThreeWayResult<T1>: ByteRepr,
{
    ret.write(array_three_way(a0, a1))
}

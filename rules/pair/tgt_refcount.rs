// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<
    T1: DefaultConstructible + ZeroInitialization,
    T2: DefaultConstructible + ZeroInitialization,
>() -> CxxPair<T1, T2> {
    CxxPair {
        first: <T1>::default_constructed(),
        second: <T2>::default_constructed(),
    }
}

fn f2<T1: CopyConstructible, T2: CopyConstructible>(
    ret: Ptr<CxxPair<T1, T2>>,
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f12<T1: MoveConstructible, T2: MoveConstructible>(
    ret: Ptr<CxxPair<T1, T2>>,
    a0: RvalueRef<CxxPair<T1, T2>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f13<T1: CopyAssignable, T2: CopyAssignable>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> Ptr<CxxPair<T1, T2>> {
    CopyAssignable::copy_assign(a0, a1).as_pointer()
}

fn f14<T1: MoveAssignable, T2: MoveAssignable>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: RvalueRef<CxxPair<T1, T2>>,
) -> Ptr<CxxPair<T1, T2>> {
    MoveAssignable::move_assign(a0, a1).as_pointer()
}

fn f17<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: LvalueRef<CxxPair<T2, T3>>,
) -> Ptr<<CxxPair<T2, T3> as TupleElement<T1>>::Type>
where
    CxxPair<T2, T3>: TupleElement<T1>,
    <CxxPair<T2, T3> as TupleElement<T1>>::Type: ByteRepr,
{
    TupleElement::<T1>::element(&a0.as_pointer())
}

fn f19<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: LvalueRef<Const<CxxPair<T2, T3>>>,
) -> Ptr<<CxxPair<T2, T3> as TupleElement<T1>>::Type>
where
    CxxPair<T2, T3>: TupleElement<T1>,
    <CxxPair<T2, T3> as TupleElement<T1>>::Type: ByteRepr,
{
    TupleElement::<T1>::element(&a0.as_pointer().const_cast())
}

fn f21<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: RvalueRef<CxxPair<T2, T3>>,
) -> Ptr<<CxxPair<T2, T3> as TupleElement<T1>>::Type>
where
    CxxPair<T2, T3>: TupleElement<T1>,
    <CxxPair<T2, T3> as TupleElement<T1>>::Type: ByteRepr,
{
    TupleElement::<T1>::element(&a0.as_pointer())
}

fn f23<
    T1: Constructor<(RvalueRef<T3>,)> + ByteRepr,
    T2: Constructor<(RvalueRef<T4>,)> + ByteRepr,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    ret: Ptr<CxxPair<T1, T2>>,
    a0: RvalueRef<CxxPair<T3, T4>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f24<
    T1: Constructor<(LvalueRef<Const<T3>>,)> + ByteRepr,
    T2: Constructor<(LvalueRef<Const<T4>>,)> + ByteRepr,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    ret: Ptr<CxxPair<T1, T2>>,
    a0: LvalueRef<Const<CxxPair<T3, T4>>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f25<
    T1: AssignableFrom<LvalueRef<Const<T3>>>,
    T2: AssignableFrom<LvalueRef<Const<T4>>>,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: LvalueRef<Const<CxxPair<T3, T4>>>,
) -> Ptr<CxxPair<T1, T2>> {
    AssignableFrom::assign_from(a0, a1).as_pointer()
}

fn f26<
    T1: AssignableFrom<RvalueRef<T3>>,
    T2: AssignableFrom<RvalueRef<T4>>,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: RvalueRef<CxxPair<T3, T4>>,
) -> Ptr<CxxPair<T1, T2>> {
    AssignableFrom::assign_from(a0, a1).as_pointer()
}

fn f27<const T1: usize, T2: ByteRepr, T3: ByteRepr>(
    a0: RvalueRef<Const<CxxPair<T2, T3>>>,
) -> Ptr<<CxxPair<T2, T3> as TupleElement<T1>>::Type>
where
    CxxPair<T2, T3>: TupleElement<T1>,
    <CxxPair<T2, T3> as TupleElement<T1>>::Type: ByteRepr,
{
    TupleElement::<T1>::element(&a0.as_pointer().const_cast())
}

fn f28<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

fn f34<
    T1: Constructor<(LvalueRef<T3>,)> + ByteRepr,
    T2: Constructor<(LvalueRef<T4>,)> + ByteRepr,
    T3: ByteRepr,
    T4: ByteRepr,
>(
    ret: Ptr<CxxPair<T1, T2>>,
    a0: LvalueRef<CxxPair<T3, T4>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f29<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f30<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    !LessThanComparable::is_less(a1, a0)
}

fn f31<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a1, a0)
}

fn f32<T1: LessThanComparable + ByteRepr, T2: LessThanComparable + ByteRepr>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    !LessThanComparable::is_less(a0, a1)
}

fn f33<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

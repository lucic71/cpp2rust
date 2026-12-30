// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1<T1: DefaultConstructible, T2: DefaultConstructible>() -> CxxPair<T1, T2> {
    CxxPair {
        first: <T1>::default_constructed(),
        second: <T2>::default_constructed(),
    }
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn t3<T1, T2>() -> T2 {
    unimplemented!()
}

unsafe fn f2<T1: CopyConstructible, T2: CopyConstructible>(
    ret: *mut CxxPair<T1, T2>,
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
) {
    Constructor::construct(ret, (a0,))
}
unsafe fn f7<
    T1: ConstructibleFrom<T3, OrphanRuleMarker>,
    T2: ConstructibleFrom<T4, OrphanRuleMarker>,
    T3,
    T4,
>(
    ret: *mut CxxPair<T1, T2>,
    a0: T3,
    a1: T4,
) {
    T1::construct_from(&raw mut (*ret).first, a0);
    T2::construct_from(&raw mut (*ret).second, a1)
}

unsafe fn f9<T1: MoveConstructible, T2: CopyConstructible>(
    ret: *mut CxxPair<T1, T2>,
    a0: RvalueRef<T1>,
    a1: LvalueRef<T2>,
) {
    ret.write(CxxPair {
        first: move_constructed(a0.as_ptr()),
        second: copy_constructed(a1.as_ptr().cast_const()),
    })
}

unsafe fn f10<T1: MoveConstructible, T2: MoveConstructible>(
    ret: *mut CxxPair<T1, T2>,
    a0: RvalueRef<T1>,
    a1: RvalueRef<T2>,
) {
    ret.write(CxxPair {
        first: move_constructed(a0.as_ptr()),
        second: move_constructed(a1.as_ptr()),
    })
}

unsafe fn f12<T1: MoveConstructible, T2: MoveConstructible>(
    ret: *mut CxxPair<T1, T2>,
    a0: RvalueRef<CxxPair<T1, T2>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f13<T1: CopyAssignable, T2: CopyAssignable>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> LvalueRef<CxxPair<T1, T2>> {
    CopyAssignable::copy_assign(a0, a1)
}

unsafe fn f14<T1: MoveAssignable, T2: MoveAssignable>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: RvalueRef<CxxPair<T1, T2>>,
) -> LvalueRef<CxxPair<T1, T2>> {
    MoveAssignable::move_assign(a0, a1)
}

unsafe fn f17<
    const T1: usize,
    T2: AddLvalueReference + ForwardLvalue,
    T3: AddLvalueReference + ForwardLvalue,
>(
    a0: LvalueRef<CxxPair<T2, T3>>,
) -> <<CxxPair<T2, T3> as TupleElement<T1>>::Type as AddLvalueReference>::Type
where
    CxxPair<T2, T3>: TupleElement<T1>,
{
    ForwardLvalue::forward_lvalue(TupleElement::<T1>::element(a0.as_ptr()).bind_lvalue())
}

unsafe fn f19<
    const T1: usize,
    T2: AddLvalueReference + ForwardLvalue,
    T3: AddLvalueReference + ForwardLvalue,
>(
    a0: LvalueRef<Const<CxxPair<T2, T3>>>,
) -> LvalueRef<Const<<CxxPair<T2, T3> as TupleElement<T1>>::Type>>
where
    CxxPair<T2, T3>: TupleElement<T1>,
{
    TupleElement::<T1>::element(a0.as_const_ptr().cast_mut()).bind_lvalue_const()
}

unsafe fn f21<
    const T1: usize,
    T2: AddLvalueReference + ForwardLvalue,
    T3: AddLvalueReference + ForwardLvalue,
>(
    a0: RvalueRef<CxxPair<T2, T3>>,
) -> RvalueRef<<CxxPair<T2, T3> as TupleElement<T1>>::Type>
where
    CxxPair<T2, T3>: TupleElement<T1>,
{
    TupleElement::<T1>::element(a0.as_ptr()).bind_rvalue()
}

unsafe fn f23<
    T1: Constructor<(RvalueRef<T3>,)>,
    T2: Constructor<(RvalueRef<T4>,)>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    ret: *mut CxxPair<T1, T2>,
    a0: RvalueRef<CxxPair<T3, T4>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f24<
    T1: Constructor<(LvalueRef<Const<T3>>,)>,
    T2: Constructor<(LvalueRef<Const<T4>>,)>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    ret: *mut CxxPair<T1, T2>,
    a0: LvalueRef<Const<CxxPair<T3, T4>>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f25<
    T1: AssignableFrom<LvalueRef<Const<T3>>>,
    T2: AssignableFrom<LvalueRef<Const<T4>>>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: LvalueRef<Const<CxxPair<T3, T4>>>,
) -> LvalueRef<CxxPair<T1, T2>> {
    AssignableFrom::assign_from(a0, a1)
}

unsafe fn f26<
    T1: AssignableFrom<RvalueRef<T3>>,
    T2: AssignableFrom<RvalueRef<T4>>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    a0: LvalueRef<CxxPair<T1, T2>>,
    a1: RvalueRef<CxxPair<T3, T4>>,
) -> LvalueRef<CxxPair<T1, T2>> {
    AssignableFrom::assign_from(a0, a1)
}

unsafe fn f27<
    const T1: usize,
    T2: AddLvalueReference + ForwardLvalue,
    T3: AddLvalueReference + ForwardLvalue,
>(
    a0: RvalueRef<Const<CxxPair<T2, T3>>>,
) -> RvalueRef<Const<<CxxPair<T2, T3> as TupleElement<T1>>::Type>>
where
    CxxPair<T2, T3>: TupleElement<T1>,
{
    TupleElement::<T1>::element(a0.as_const_ptr().cast_mut()).bind_rvalue_const()
}

unsafe fn f28<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

unsafe fn f29<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

unsafe fn f30<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    !LessThanComparable::is_less(a1, a0)
}

unsafe fn f31<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a1, a0)
}

unsafe fn f32<T1: LessThanComparable, T2: LessThanComparable>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    !LessThanComparable::is_less(a0, a1)
}

unsafe fn f33<T1: Cpp17EqualityComparable<T1>, T2: Cpp17EqualityComparable<T2>>(
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<CxxPair<T1, T2>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f34<
    T1: Constructor<(LvalueRef<T3>,)>,
    T2: Constructor<(LvalueRef<T4>,)>,
    T3: ZeroInitialization,
    T4: ZeroInitialization,
>(
    ret: *mut CxxPair<T1, T2>,
    a0: LvalueRef<CxxPair<T3, T4>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f35<T1: DefaultConstructible, T2: DefaultConstructible>(ret: *mut CxxPair<T1, T2>) {
    Constructor::construct(ret, ())
}

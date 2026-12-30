// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1<T1, T2>() -> Map<T1, CxxPair<T1, T2>> {
    Map::new()
}

fn t4() -> usize {
    0_usize
}

fn t5<T1>() -> T1 {
    unimplemented!()
}

fn t6<T1, T2>() -> T2 {
    unimplemented!()
}

unsafe fn f1<T1: LessThanComparable + CopyConstructible, T2: DefaultConstructible>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<T2> {
    (*a0.as_ptr()).subscript(&*a1.as_const_ptr(), || <T2>::default_constructed())
}

unsafe fn f2<T1, T2>(a0: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>) -> usize {
    (*a0.as_const_ptr()).len()
}

unsafe fn f3<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: ParameterObject<BidirectionalIterator<CxxPair<T1, T2>>>,
) {
    ret.write((*a0.as_ptr()).erase(&*a1.as_ptr()))
}

unsafe fn f5<T1, T2>(ret: *mut Map<T1, CxxPair<T1, T2>>) {
    ret.write(Map::new())
}

unsafe fn f6<T1: LessThanComparable + CopyConstructible, T2: CopyConstructible>(
    ret: *mut Map<T1, CxxPair<T1, T2>>,
    a0: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f7<T1: LessThanComparable, T2>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<T2> {
    let __entry = (*a0.as_ptr())
        .get(&*a1.as_const_ptr())
        .expect("out of range!");
    (&raw mut (*__entry).second).bind_lvalue()
}

unsafe fn f8<T1: LessThanComparable + MoveConstructible, T2: DefaultConstructible>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: RvalueRef<T1>,
) -> LvalueRef<T2> {
    (*a0.as_ptr()).subscript_move(a1.as_ptr(), || <T2>::default_constructed())
}

unsafe fn f9<T1, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>,
) {
    ret.write((*a0.as_const_ptr()).end())
}

unsafe fn f10<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<T1>>,
) {
    ret.write((*a0.as_ptr()).find(&*a1.as_const_ptr()))
}

unsafe fn f12<T1, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
) {
    ret.write((*a0.as_ptr()).begin())
}

unsafe fn f14<T1, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
) {
    ret.write((*a0.as_ptr()).end())
}

unsafe fn f15<T1: LessThanComparable, T2>(
    a0: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<Const<T2>> {
    let __entry = (*a0.as_const_ptr())
        .get(&*a1.as_const_ptr())
        .expect("out of range!");
    (&raw const (*__entry).second).bind_lvalue_const()
}

unsafe fn f17<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>,
    a1: LvalueRef<Const<T1>>,
) {
    ret.write((*a0.as_const_ptr()).find(&*a1.as_const_ptr()))
}

unsafe fn f24<T1, T2>(ret: *mut Map<T1, CxxPair<T1, T2>>, a0: RvalueRef<Map<T1, CxxPair<T1, T2>>>) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f25<T1, T2>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: RvalueRef<Map<T1, CxxPair<T1, T2>>>,
) -> LvalueRef<Map<T1, CxxPair<T1, T2>>>
where
    Map<T1, CxxPair<T1, T2>>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

unsafe fn f26<T1: LessThanComparable + CopyConstructible, T2: CopyConstructible>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>,
) -> LvalueRef<Map<T1, CxxPair<T1, T2>>> {
    CopyAssignable::copy_assign(a0, a1)
}

unsafe fn f27<T1: LessThanComparable, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: ParameterObject<BidirectionalIterator<CxxPair<T1, T2>>>,
) {
    ret.write((*a0.as_ptr()).erase(&*a1.as_ptr()))
}

unsafe fn f28<T1: LessThanComparable, T2>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<T1>>,
) -> usize {
    (*a0.as_ptr()).erase_key(&*a1.as_const_ptr())
}

unsafe fn f29<T1, T2>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Const<Map<T1, CxxPair<T1, T2>>>>,
) {
    ret.write((*a0.as_const_ptr()).begin())
}

unsafe fn f67<
    T1: LessThanComparable + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
    T4: Cpp17Allocator<ValueType = CxxPair<T1, T2>> + ZeroInitialization,
    T5,
>(
    ret: *mut CxxPair<BidirectionalIterator<CxxPair<T1, T2>>, bool>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    ret.write((*a0.as_ptr()).emplace(map_emplace_constructed::<CxxPair<T1, T2>, T4, _, _>(a1)))
}

unsafe fn f68<
    T1: LessThanComparable + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
    T4: Cpp17Allocator<ValueType = CxxPair<T1, T2>> + ZeroInitialization,
    T5,
>(
    ret: *mut BidirectionalIterator<CxxPair<T1, T2>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: ParameterObject<BidirectionalIterator<CxxPair<T1, T2>>>,
    a2: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let _ = a1;
    ret.write(
        (*a0.as_ptr())
            .emplace(map_emplace_constructed::<CxxPair<T1, T2>, T4, _, _>(a2))
            .first,
    )
}

unsafe fn f73<
    T1: LessThanComparable + CopyConstructible,
    T2: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker> + ZeroInitialization,
    T3,
    T4: ZeroInitialization,
    T5,
>(
    ret: *mut CxxPair<BidirectionalIterator<CxxPair<T1, T2>>, bool>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: LvalueRef<Const<T1>>,
    a2: T5,
) {
    let __args = a2;
    ret.write(
        (*a0.as_ptr()).try_emplace(copy_constructed(a1.as_const_ptr()), || {
            map_emplace_constructed::<T2, T4, _, _>(__args)
        }),
    )
}

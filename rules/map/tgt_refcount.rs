// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;

fn t1<T1: ByteRepr, T2>() -> Map<T1, CxxPair<T1, T2>> {
    Map::new()
}

fn f1<
    T1: ReferenceFrom<T3> + LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr,
    T2: DefaultConstructible + ZeroInitialization + ByteRepr,
    T3,
>(
    a0: &mut Map<T1, CxxPair<T1, T2>>,
    a1: T3,
) -> Ptr<T2> {
    a0.subscript(a1, || <T2>::default_constructed())
}

fn f2<T1: ByteRepr, T2>(a0: &Map<T1, CxxPair<T1, T2>>) -> usize {
    a0.len()
}

fn f3<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
    a1: ParameterObject<BidirectionalIterator<CxxPair<T1, T2>>>,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::erase(a0, a1)
}

fn f5<T1: ByteRepr, T2>() -> Map<T1, CxxPair<T1, T2>> {
    Map::new()
}

fn f6<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    ret: Ptr<Map<T1, CxxPair<T1, T2>>>,
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
) {
    Constructor::construct(ret, (a0.bind_lvalue_const(),))
}

fn f7<T1: ReferenceFrom<T3> + LessThanComparable + ByteRepr, T2: ByteRepr, T3>(
    a0: &Map<T1, CxxPair<T1, T2>>,
    a1: T3,
) -> Ptr<T2> {
    field_ptr!(a0.get(a1).expect("out of range!"), second)
}

fn f8<
    T1: LessThanComparable + MoveConstructible + ZeroInitialization + ByteRepr,
    T2: DefaultConstructible + ZeroInitialization + ByteRepr,
>(
    a0: &mut Map<T1, CxxPair<T1, T2>>,
    a1: Ptr<T1>,
) -> Ptr<T2> {
    a0.subscript_move(a1, || <T2>::default_constructed())
}

fn f9<T1: ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::end(a0)
}

fn f10<T1: ReferenceFrom<T3> + LessThanComparable + ByteRepr, T2: ByteRepr, T3>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
    a1: T3,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::find(a0, a1)
}

fn f12<T1: ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::begin(a0)
}

fn f14<T1: ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::end(a0)
}

fn f15<T1: ReferenceFrom<T3> + LessThanComparable + ByteRepr, T2: ByteRepr, T3>(
    a0: &Map<T1, CxxPair<T1, T2>>,
    a1: T3,
) -> Ptr<T2> {
    field_ptr!(a0.get(a1).expect("out of range!"), second)
}

fn f17<T1: ReferenceFrom<T3> + LessThanComparable + ByteRepr, T2: ByteRepr, T3>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
    a1: T3,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::find(a0, a1)
}

fn f24<T1: ByteRepr, T2: ByteRepr>(a0: &mut Map<T1, CxxPair<T1, T2>>) -> Map<T1, CxxPair<T1, T2>> {
    std::mem::take(a0)
}

fn f25<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: RvalueRef<Map<T1, CxxPair<T1, T2>>>,
) -> Ptr<Map<T1, CxxPair<T1, T2>>>
where
    Map<T1, CxxPair<T1, T2>>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1).as_pointer()
}

fn f26<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    a0: &mut Map<T1, CxxPair<T1, T2>>,
    a1: Ptr<Map<T1, CxxPair<T1, T2>>>,
) -> &mut Map<T1, CxxPair<T1, T2>> {
    *a0 = copy_constructed(a1);
    a0
}

fn f27<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
    a1: ParameterObject<BidirectionalIterator<CxxPair<T1, T2>>>,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::erase(a0, a1)
}

fn f28<T1: ReferenceFrom<T3> + LessThanComparable + ByteRepr, T2: ByteRepr, T3>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
    a1: T3,
) -> usize {
    Map::erase_key(a0, a1)
}

fn f29<T1: ByteRepr, T2: ByteRepr>(
    a0: Ptr<Map<T1, CxxPair<T1, T2>>>,
) -> BidirectionalIterator<CxxPair<T1, T2>> {
    Map::begin(a0)
}

fn f67<
    T1: LessThanComparable + ZeroInitialization + ByteRepr,
    T2: ZeroInitialization + ByteRepr,
    T3,
    T4: Cpp17Allocator<ValueType = CxxPair<T1, T2>> + ZeroInitialization,
    T5,
>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: T5,
) -> CxxPair<BidirectionalIterator<CxxPair<T1, T2>>, bool>
where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let __entry = map_emplace_constructed::<CxxPair<T1, T2>, T4, _, _>(a1);
    let (__it, __inserted) = Map::emplace_entry(a0.as_pointer(), __entry);
    CxxPair {
        first: __it,
        second: __inserted,
    }
}

fn f68<
    T1: LessThanComparable + ZeroInitialization + ByteRepr,
    T2: ZeroInitialization + ByteRepr,
    T3,
    T4: Cpp17Allocator<ValueType = CxxPair<T1, T2>> + ZeroInitialization,
    T5,
>(
    ret: Ptr<BidirectionalIterator<CxxPair<T1, T2>>>,
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: ParameterObject<BidirectionalIterator<CxxPair<T1, T2>>>,
    a2: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let _ = a1;
    let __entry = map_emplace_constructed::<CxxPair<T1, T2>, T4, _, _>(a2);
    ret.write(Map::emplace_entry(a0.as_pointer(), __entry).0)
}

fn f73<
    T1: ReferenceFrom<T6> + LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr,
    T2: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker> + ZeroInitialization,
    T3,
    T4: ZeroInitialization + ByteRepr,
    T5,
    T6,
>(
    a0: LvalueRef<Map<T1, CxxPair<T1, T2>>>,
    a1: T6,
    a2: T5,
) -> CxxPair<BidirectionalIterator<CxxPair<T1, T2>>, bool> {
    let __args = a2;
    let (__it, __inserted) = Map::try_emplace(a0.as_pointer(), a1, || {
        map_emplace_constructed::<T2, T4, _, _>(__args)
    });
    CxxPair {
        first: __it,
        second: __inserted,
    }
}

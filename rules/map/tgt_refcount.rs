// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t1<T1: ByteRepr, T2>() -> Map<T1, (Value<T1>, Value<T2>)> {
    Map::new()
}

fn f1<
    T1: LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr,
    T2: DefaultConstructible + ZeroInitialization + ByteRepr,
>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<T2> {
    let __map = a0.as_pointer();
    let __key = a1.as_pointer();
    __map.with_mut(|__m| __m.subscript(__key, || <T2>::default_constructed()))
}

fn f2<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>) -> usize {
    a0.as_pointer().with(|__m| __m.len())
}

fn f3<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
) {
    ret.write(Map::erase(a0.as_pointer(), a1))
}

fn f5<T1: ByteRepr, T2: ByteRepr>(ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>) {
    ret.write(Map::new())
}

fn f6<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f7<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<T2> {
    let __map = a0.as_pointer();
    let __key = a1.as_pointer();
    __map
        .with(|__m| __m.get(&__key))
        .expect("out of range!")
        .borrow()
        .1
        .as_pointer()
        .bind_lvalue()
}

fn f8<
    T1: LessThanComparable + MoveConstructible + ZeroInitialization + ByteRepr,
    T2: DefaultConstructible + ZeroInitialization + ByteRepr,
>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: RvalueRef<T1>,
) -> LvalueRef<T2> {
    let __map = a0.as_pointer();
    let __key = a1.as_pointer();
    __map.with_mut(|__m| __m.subscript_move(__key, || <T2>::default_constructed()))
}

fn f9<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>,
) {
    ret.write(Map::end(a0.as_pointer()))
}

fn f10<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<T1>>,
) {
    ret.write(Map::find(a0.as_pointer(), &a1.as_pointer()))
}

fn f12<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(Map::begin(a0.as_pointer()))
}

fn f14<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(Map::end(a0.as_pointer()))
}

fn f15<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<Const<T2>> {
    let __map = a0.as_pointer();
    let __key = a1.as_pointer();
    __map
        .with(|__m| __m.get(&__key))
        .expect("out of range!")
        .borrow()
        .1
        .as_pointer()
        .bind_lvalue_const()
}

fn f17<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>,
    a1: LvalueRef<Const<T1>>,
) {
    ret.write(Map::find(a0.as_pointer(), &a1.as_pointer()))
}

fn f24<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<Map<T1, (Value<T1>, Value<T2>)>>,
    a0: RvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
) {
    ret.write(a0.as_pointer().with_mut(std::mem::take))
}

fn f25<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: RvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
) -> LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>
where
    Map<T1, (Value<T1>, Value<T2>)>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

fn f26<
    T1: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    T2: CopyConstructible + ZeroInitialization + ByteRepr,
>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>,
) -> LvalueRef<Map<T1, (Value<T1>, Value<T2>)>> {
    CopyAssignable::copy_assign(a0, a1)
}

fn f27<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
) {
    ret.write(Map::erase(a0.as_pointer(), a1))
}

fn f28<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<T1>>,
) -> usize {
    Map::erase_key(a0.as_pointer(), &a1.as_pointer())
}

fn f29<T1: ByteRepr, T2: ByteRepr>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Const<Map<T1, (Value<T1>, Value<T2>)>>>,
) {
    ret.write(Map::begin(a0.as_pointer()))
}

fn f67<
    T1: LessThanComparable + ZeroInitialization + ByteRepr,
    T2: ZeroInitialization + ByteRepr,
    T3,
    T4: Cpp17Allocator<ValueType = (Value<T1>, Value<T2>)> + ZeroInitialization,
    T5,
>(
    ret: Ptr<(
        Value<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
        Value<bool>,
    )>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let __entry = map_emplace_constructed::<(Value<T1>, Value<T2>), T4, _, _>(a1);
    let (__it, __inserted) = Map::emplace(a0.as_pointer(), &__entry.0.as_pointer(), || __entry);
    ret.write((
        Rc::new(RefCell::new(__it)),
        Rc::new(RefCell::new(__inserted)),
    ))
}

fn f68<
    T1: LessThanComparable + ZeroInitialization + ByteRepr,
    T2: ZeroInitialization + ByteRepr,
    T3,
    T4: Cpp17Allocator<ValueType = (Value<T1>, Value<T2>)> + ZeroInitialization,
    T5,
>(
    ret: Ptr<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: ParameterObject<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
    a2: T5,
) where
    <T4 as Cpp17Allocator>::ValueType: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker>,
{
    let _ = a1;
    let __entry = map_emplace_constructed::<(Value<T1>, Value<T2>), T4, _, _>(a2);
    ret.write(Map::emplace(a0.as_pointer(), &__entry.0.as_pointer(), || __entry).0)
}

fn f73<
    T1: LessThanComparable + ZeroInitialization + CopyConstructible + ByteRepr,
    T2: Cpp17EmplaceConstructible<T4, T5, OrphanRuleMarker> + ZeroInitialization,
    T3,
    T4: ZeroInitialization + ByteRepr,
    T5,
>(
    ret: Ptr<(
        Value<BidirectionalIterator<(Value<T1>, Value<T2>)>>,
        Value<bool>,
    )>,
    a0: LvalueRef<Map<T1, (Value<T1>, Value<T2>)>>,
    a1: LvalueRef<Const<T1>>,
    a2: T5,
) {
    let __args = a2;
    let __map = a0.as_pointer();
    let __key = a1.as_pointer();
    let (__it, __inserted) = Map::emplace(__map, &__key, || {
        (
            Rc::new(RefCell::new(copy_constructed(__key.clone()))),
            Rc::new(RefCell::new(map_emplace_constructed::<T2, T4, _, _>(
                __args,
            ))),
        )
    });
    ret.write((
        Rc::new(RefCell::new(__it)),
        Rc::new(RefCell::new(__inserted)),
    ))
}

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t4<T1: ByteRepr>() -> LvalueRef<T1> {
    Default::default()
}

fn t5<T1: ByteRepr>() -> LvalueRef<Const<T1>> {
    Default::default()
}

fn f1<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>) -> LvalueRef<T1> {
    let __p = a0.as_pointer();
    let __n = __p.with(|__v| __v.len()) - 1;
    __p.decay().offset(__n).bind_lvalue()
}

fn f2<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>) -> LvalueRef<T1> {
    a0.as_pointer().decay().bind_lvalue()
}

fn f8<T1: ByteRepr>(ret: Ptr<Vec<T1>>, a0: LvalueRef<Const<Vec<T1>>>)
where
    Vec<T1>: CopyConstructible,
{
    Constructor::construct(ret, (a0,))
}

fn f10<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>, a1: LvalueRef<Const<Vec<T1>>>) -> LvalueRef<Vec<T1>>
where
    Vec<T1>: CopyConstructible + ZeroInitialization,
{
    let __dst = a0.as_pointer();
    __dst.write(copy_constructed(a1.as_pointer()));
    __dst.bind_lvalue()
}

fn f11<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<Vec<T1>>) -> LvalueRef<Vec<T1>>
where
    Vec<T1>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

fn f12<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization + ByteRepr,
    T3,
>(
    a0: LvalueRef<Vec<T1>>,
    a1: T3,
) -> LvalueRef<T1> {
    deque_emplace_back::<T1, T2, _, _>(a0, a1).bind_lvalue()
}

fn f15<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization + ByteRepr,
    T3,
>(
    a0: LvalueRef<Vec<T1>>,
    a1: T3,
) {
    deque_emplace_back::<T1, T2, _, _>(a0, a1);
}

fn f3<T1: ByteRepr>(a0: LvalueRef<Const<Vec<T1>>>) -> bool {
    a0.as_pointer().with(|__v| __v.is_empty())
}

fn f4<T1: MoveConstructible + ZeroInitialization>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<T1>) {
    let __dst = a0.as_pointer();
    let __value = move_constructed(&a1.as_pointer());
    __dst.with_mut(|__v| __v.push(__value))
}

fn f5<T1: ByteRepr>(a0: LvalueRef<Vec<T1>>) -> T1 {
    a0.as_pointer().with_mut(|__v| __v.remove(0))
}

fn f7<T1: CopyConstructible + ZeroInitialization>(
    a0: LvalueRef<Vec<T1>>,
    a1: LvalueRef<Const<T1>>,
) {
    let __dst = a0.as_pointer();
    let __value = copy_constructed(a1.as_pointer());
    __dst.with_mut(|__v| __v.push(__value))
}

fn f9<T1: ByteRepr>(ret: Ptr<Vec<T1>>, a0: RvalueRef<Vec<T1>>)
where
    Vec<T1>: MoveConstructible,
{
    Constructor::construct(ret, (a0,))
}

fn f14<T1: ByteRepr>(ret: Ptr<Vec<T1>>) {
    ret.write(Vec::new())
}

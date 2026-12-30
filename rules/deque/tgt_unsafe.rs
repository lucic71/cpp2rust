// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

// TODO: it should be VecDeque, but we don't have the neccessary infrastructure in Ptr<> to
// make this work.
fn t1<T1>() -> Vec<T1> {
    Default::default()
}

fn t2() -> usize {
    0_usize
}

fn t3<T1>() -> T1 {
    unimplemented!()
}

fn t4<T1>() -> LvalueRef<T1> {
    Default::default()
}

fn t5<T1>() -> LvalueRef<Const<T1>> {
    Default::default()
}

unsafe fn f1<T1>(a0: LvalueRef<Vec<T1>>) -> LvalueRef<T1> {
    let __v = &mut *a0.as_ptr();
    let __n = __v.len() - 1;
    (&mut __v[__n]).bind_lvalue()
}

unsafe fn f2<T1>(a0: LvalueRef<Vec<T1>>) -> LvalueRef<T1> {
    let __v = &mut *a0.as_ptr();
    (&mut __v[0]).bind_lvalue()
}

unsafe fn f3<T1>(a0: LvalueRef<Const<Vec<T1>>>) -> bool {
    (&*a0.as_const_ptr()).is_empty()
}

unsafe fn f4<T1: MoveConstructible>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<T1>) {
    (&mut *a0.as_ptr()).push(move_constructed(a1.as_ptr()))
}

unsafe fn f5<T1>(a0: LvalueRef<Vec<T1>>) -> T1 {
    (&mut *a0.as_ptr()).remove(0)
}

unsafe fn f7<T1: CopyConstructible>(a0: LvalueRef<Vec<T1>>, a1: LvalueRef<Const<T1>>) {
    (&mut *a0.as_ptr()).push(copy_constructed(a1.as_const_ptr()))
}

unsafe fn f8<T1: CopyConstructible>(ret: *mut Vec<T1>, a0: LvalueRef<Const<Vec<T1>>>) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f9<T1>(ret: *mut Vec<T1>, a0: RvalueRef<Vec<T1>>) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f10<T1: CopyConstructible>(
    a0: LvalueRef<Vec<T1>>,
    a1: LvalueRef<Const<Vec<T1>>>,
) -> LvalueRef<Vec<T1>> {
    CopyAssignable::copy_assign(a0, a1)
}

unsafe fn f11<T1>(a0: LvalueRef<Vec<T1>>, a1: RvalueRef<Vec<T1>>) -> LvalueRef<Vec<T1>>
where
    Vec<T1>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

unsafe fn f12<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
>(
    a0: LvalueRef<Vec<T1>>,
    a1: T3,
) -> LvalueRef<T1> {
    deque_emplace_back::<T1, T2, _, _>(&mut *a0.as_ptr(), a1).bind_lvalue()
}

unsafe fn f15<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker> + ZeroInitialization,
    T2: ZeroInitialization,
    T3,
>(
    a0: LvalueRef<Vec<T1>>,
    a1: T3,
) {
    deque_emplace_back::<T1, T2, _, _>(&mut *a0.as_ptr(), a1);
}

unsafe fn f14<T1>(ret: *mut Vec<T1>) {
    ret.write(Vec::new())
}

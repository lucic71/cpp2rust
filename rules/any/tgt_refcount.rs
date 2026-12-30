// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t1() -> Option<Rc<dyn std::any::Any>> {
    None
}

fn f1(ret: Ptr<Option<Rc<dyn std::any::Any>>>) {
    ret.write(None)
}

fn f6(a0: LvalueRef<Option<Rc<dyn std::any::Any>>>) {
    a0.as_pointer().write(None)
}

fn f8(a0: LvalueRef<Const<Option<Rc<dyn std::any::Any>>>>) -> bool {
    a0.as_pointer()
        .with(|__a: &Option<Rc<dyn std::any::Any>>| __a.is_some())
}

fn f14<T1: Decay, T2>(
    a0: LvalueRef<Option<Rc<dyn std::any::Any>>>,
    a1: T2,
) -> LvalueRef<DecayT<T1>>
where
    <T1 as Decay>::Type: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization + ByteRepr,
{
    let __value = new_object::<DecayT<T1>, _, _>(a1);
    let __ptr = __value.as_pointer();
    a0.as_pointer().write(Some(__value));
    __ptr.bind_lvalue()
}

fn f19<T1: ByteRepr>(a0: Ptr<Option<Rc<dyn std::any::Any>>>) -> Ptr<T1> {
    if a0.is_null() {
        Ptr::null()
    } else {
        a0.with(|__a: &Option<Rc<dyn std::any::Any>>| {
            match __a.clone().map(|__r| __r.downcast::<RefCell<T1>>()) {
                Some(Ok(__v)) => __v.as_pointer(),
                _ => Ptr::null(),
            }
        })
    }
}

fn f27<T1: Decay, T2>(ret: Ptr<Option<Rc<dyn std::any::Any>>>, a0: T2)
where
    <T1 as Decay>::Type: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization + ByteRepr,
{
    ret.write(Some(new_object::<DecayT<T1>, _, _>(a0)))
}

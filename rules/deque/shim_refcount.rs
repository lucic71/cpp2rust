// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AsPointer, ByteRepr, Cpp17EmplaceConstructible, LvalueRef, Ptr, Value, ZeroInitialization,
};
use std::cell::RefCell;
use std::rc::Rc;

pub fn deque_emplace_back<T, A, O, Args>(this: LvalueRef<Vec<T>>, args: Args) -> Ptr<T>
where
    T: Cpp17EmplaceConstructible<A, Args, O> + ZeroInitialization,
    A: ByteRepr + ZeroInitialization,
{
    let this = this.as_pointer();
    let alloc: Value<A> = Rc::new(RefCell::new(A::zero_init()));
    let n = this.with_mut(|elems: &mut Vec<T>| {
        elems.push(T::zero_init());
        elems.len() - 1
    });
    let p = this.decay().offset(n);
    <T as Cpp17EmplaceConstructible<A, Args, O>>::emplace_construct(
        LvalueRef::bind(alloc.as_pointer()),
        p.clone(),
        args,
    );
    p
}

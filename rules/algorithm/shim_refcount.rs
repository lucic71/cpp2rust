// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AsPointer, BinaryPredicate, ByteRepr, ConstReferenceBinding, ConvertibleTo,
    CppRandomAccessIterator, LvalueRef, ParameterObject, Ptr, ReferenceBinding, RvalueRef,
    Subscripting, Subtraction, Value, reorder,
};
use std::cell::RefCell;
use std::rc::Rc;

// [stable.sort]
pub fn stable_sort<I, T, C>(
    first: ParameterObject<I>,
    last: ParameterObject<I>,
    comp: ParameterObject<C>,
) where
    I: CppRandomAccessIterator<T>,
    T: ByteRepr,
    C: BinaryPredicate<LvalueRef<T>, LvalueRef<T>>,
{
    let distance: Value<isize> = Rc::new(RefCell::new(0));
    Subtraction::subtraction(
        distance.as_pointer(),
        last.as_pointer().bind_lvalue_const(),
        first.as_pointer().bind_lvalue_const(),
    );
    let n: isize = distance.as_pointer().read();
    let at = |i: isize| -> Ptr<T> {
        let index: Value<isize> = Rc::new(RefCell::new(i));
        Subscripting::subscripting(
            first.as_pointer().bind_lvalue_const(),
            index.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let less = |a: Ptr<T>, b: Ptr<T>| -> bool {
        let result: Value<C::InvocableResult> = Rc::new(RefCell::new(C::invoke(
            comp.as_pointer().bind_lvalue(),
            (a.bind_lvalue(), b.bind_lvalue()),
        )));
        let value: Value<bool> = Rc::new(RefCell::new(false));
        <C::InvocableResult as ConvertibleTo<bool>>::convert(
            value.as_pointer(),
            RvalueRef::bind(result.as_pointer()),
        );
        *value.borrow()
    };
    let mut order: Vec<isize> = (0..n).collect();
    order.sort_by(|&x, &y| {
        if less(at(x), at(y)) {
            std::cmp::Ordering::Less
        } else if less(at(y), at(x)) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    reorder(order, at);
}

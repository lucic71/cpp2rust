// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AsPointer, AssignableFrom, ByteRepr, ConstructibleFrom, Constructor, LvalueRef, MoveAssignable,
    Ptr, RvalueRef, Swappable, Value, ZeroInitialization,
};
use std::cell::RefCell;
use std::rc::Rc;

// A new object on the heap, constructed in place from args.
pub fn new_object<T, O, Args>(args: Args) -> Value<T>
where
    T: ConstructibleFrom<Args, O> + ZeroInitialization,
{
    let object: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    T::construct_from(object.as_pointer(), args);
    object
}

pub trait CppArray<T> {}

impl<T> crate::IsNothrowMoveConstructible for Option<Value<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Value<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::Decay for Option<Value<T>> {
    type Type = Self;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::Decay for Option<Box<T>> {
    type Type = Self;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<[T]>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<[T]>> {
    type Type = crate::FalseType;
}

impl<T> crate::Decay for Option<Box<[T]>> {
    type Type = Self;
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ByteRepr> crate::Destructible for Option<Value<T>> {
    fn destroy(_this: LvalueRef<Self>) {}
}

impl<T> Constructor<()> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(None);
    }
}

impl<T> Constructor<(RvalueRef<Self>,)> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(Option::take);
        this.as_pointer().with_mut(|dst| *dst = value);
        this
    }
}

impl<T: ByteRepr> AssignableFrom<RvalueRef<Self>> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn assign_from(this: LvalueRef<Self>, rhs: RvalueRef<Self>) -> LvalueRef<Self> {
        <Self as MoveAssignable>::move_assign(LvalueRef::bind(this.as_pointer()), rhs);
        this
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(Option::take));
    }
}

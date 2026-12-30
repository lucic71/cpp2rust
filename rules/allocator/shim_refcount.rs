// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    ByteRepr, Const, Constructor, Cpp17Allocator, Cpp17EqualityComparable, Destructible, LvalueRef,
    MoveAssignable, NotEqualComparable, Ptr, RvalueRef, ZeroInitialization,
};
use std::marker::PhantomData;

// std::allocator<T> in the refcount model.
pub struct CxxAllocator<T>(PhantomData<T>);

impl<T> ZeroInitialization for CxxAllocator<T> {
    fn zero_init() -> Self {
        Self(PhantomData)
    }
}

impl<T> crate::IsNothrowMoveConstructible for CxxAllocator<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for CxxAllocator<T> {
    type Type = crate::TrueType;
}

impl<T> crate::Decay for CxxAllocator<T> {
    type Type = Self;
}

impl<T: ByteRepr, C: Constructor<Args>, Args> crate::Cpp17AllocatorConstruct<C, Args>
    for CxxAllocator<T>
{
    fn construct(_this: LvalueRef<Self>, p: Ptr<C>, args: Args) {
        C::construct(p, args)
    }
}

impl<T: ByteRepr, C: ByteRepr> crate::Cpp17AllocatorDestroy<C> for CxxAllocator<T> {}

impl<T: ByteRepr> ByteRepr for CxxAllocator<T> {}

impl<T: ByteRepr> Constructor<()> for CxxAllocator<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self(PhantomData));
    }
}

impl<T: ByteRepr> Destructible for CxxAllocator<T> {
    fn destroy(_: LvalueRef<Self>) {}
}

impl<T: ByteRepr> Constructor<(RvalueRef<Self>,)> for CxxAllocator<T> {
    fn construct(this: Ptr<Self>, _: (RvalueRef<Self>,)) {
        this.write(Self(PhantomData));
    }
}

impl<T: ByteRepr> Constructor<(LvalueRef<Const<Self>>,)> for CxxAllocator<T> {
    fn construct(this: Ptr<Self>, _: (LvalueRef<Const<Self>>,)) {
        this.write(Self(PhantomData));
    }
}

impl<T: ByteRepr> Cpp17EqualityComparable for CxxAllocator<T> {
    type EqualResult = bool;

    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(_: LvalueRef<Const<Self>>, _: LvalueRef<Const<Self>>) -> bool {
        true
    }
}

impl<T: ByteRepr> NotEqualComparable for CxxAllocator<T> {
    type NotEqualResult = bool;

    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(_: LvalueRef<Const<Self>>, _: LvalueRef<Const<Self>>) -> bool {
        false
    }
}

impl<T: ByteRepr> MoveAssignable for CxxAllocator<T> {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        this
    }
}

impl<T: ZeroInitialization + ByteRepr> Cpp17Allocator for CxxAllocator<T> {
    type ValueType = T;
    type SizeType = usize;
    type DifferenceType = isize;
    type PropagateOnContainerCopyAssignment = crate::FalseType;
    type PropagateOnContainerMoveAssignment = crate::TrueType;
    type PropagateOnContainerSwap = crate::FalseType;
    type IsAlwaysEqual = crate::TrueType;

    fn allocate(_: LvalueRef<Self>, n: usize) -> Ptr<T> {
        allocate(n)
    }

    fn deallocate(_: LvalueRef<Self>, p: Ptr<T>, _: usize) {
        free(p);
    }
}

fn allocate<T: ZeroInitialization + ByteRepr>(n: usize) -> Ptr<T> {
    if n == 0 {
        return Ptr::null();
    }
    Ptr::alloc_array((0..n).map(|_| T::zero_init()).collect())
}

fn free<T: ByteRepr>(start: Ptr<T>) {
    if !start.is_null() {
        start.delete();
    }
}

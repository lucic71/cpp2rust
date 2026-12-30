// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, Const, ConstructorUnsafe, Cpp17AllocatorUnsafe, Cpp17EqualityComparableUnsafe,
    DestructibleUnsafe, LvalueRefUnsafe, MoveAssignableUnsafe, NotEqualComparableUnsafe,
    RvalueRefUnsafe, ZeroInitializationUnsafe,
};
use std::marker::PhantomData;
use std::mem::MaybeUninit;

// std::allocator<T> in the unsafe model.
pub struct CxxAllocatorUnsafe<T>(PhantomData<T>);

impl<T: 'static> ByteRepr for CxxAllocatorUnsafe<T> {}

impl<T> ZeroInitializationUnsafe for CxxAllocatorUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self(PhantomData)
    }
}

impl<T> crate::IsNothrowMoveConstructible for CxxAllocatorUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for CxxAllocatorUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::Decay for CxxAllocatorUnsafe<T> {
    type Type = Self;
}

impl<T, C: ConstructorUnsafe<Args>, Args> crate::Cpp17AllocatorConstructUnsafe<C, Args>
    for CxxAllocatorUnsafe<T>
{
    unsafe fn construct(_this: LvalueRefUnsafe<Self>, p: *mut C, args: Args) {
        unsafe { C::construct(p, args) }
    }
}

impl<T, C> crate::Cpp17AllocatorDestroyUnsafe<C> for CxxAllocatorUnsafe<T> {}

impl<T> ConstructorUnsafe<()> for CxxAllocatorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self(PhantomData)) }
    }
}

impl<T> DestructibleUnsafe for CxxAllocatorUnsafe<T> {
    unsafe fn destroy(_: LvalueRefUnsafe<Self>) {}
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxAllocatorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: (RvalueRefUnsafe<Self>,)) {
        unsafe { this.write(Self(PhantomData)) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxAllocatorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { this.write(Self(PhantomData)) }
    }
}

impl<T: 'static> Cpp17EqualityComparableUnsafe for CxxAllocatorUnsafe<T> {
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(a, b)) }
    }

    unsafe fn is_equal(_: LvalueRefUnsafe<Const<Self>>, _: LvalueRefUnsafe<Const<Self>>) -> bool {
        true
    }
}

impl<T: 'static> NotEqualComparableUnsafe for CxxAllocatorUnsafe<T> {
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(a, b)) }
    }

    unsafe fn is_not_equal(
        _: LvalueRefUnsafe<Const<Self>>,
        _: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        false
    }
}

impl<T> MoveAssignableUnsafe for CxxAllocatorUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        _: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        this
    }
}

impl<T: ZeroInitializationUnsafe> Cpp17AllocatorUnsafe for CxxAllocatorUnsafe<T> {
    type ValueType = T;
    type SizeType = usize;
    type DifferenceType = isize;
    type PropagateOnContainerCopyAssignment = crate::FalseType;
    type PropagateOnContainerMoveAssignment = crate::TrueType;
    type PropagateOnContainerSwap = crate::FalseType;
    type IsAlwaysEqual = crate::TrueType;

    unsafe fn allocate(_: LvalueRefUnsafe<Self>, n: usize) -> *mut T {
        allocate_unsafe(n)
    }

    unsafe fn deallocate(_: LvalueRefUnsafe<Self>, p: *mut T, n: usize) {
        unsafe { free_unsafe(p, n) }
    }
}

fn allocate_unsafe<T>(n: usize) -> *mut T {
    if n == 0 {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::<[T]>::new_uninit_slice(n)).cast()
}

/// # Safety
/// `start` is null, or the start of an allocation of `cap` objects, none of
/// which is alive.
unsafe fn free_unsafe<T>(start: *mut T, cap: usize) {
    if !start.is_null() {
        let slots = std::ptr::slice_from_raw_parts_mut(start.cast::<MaybeUninit<T>>(), cap);
        drop(unsafe { Box::from_raw(slots) });
    }
}

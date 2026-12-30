// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AllocationResult, BoolConstant, Const, ConstructorUnsafe, CopyAssignableUnsafe,
    CopyConstructibleUnsafe, Cpp17EqualityComparableUnsafe, DestructibleUnsafe, FalseType,
    LvalueRefUnsafe, MoveAssignableUnsafe, NumericLimits, RvalueRefUnsafe, SwappableUnsafe,
    TrueType, ZeroInitializationUnsafe, default_max_size,
};
use std::ops::Div;

pub trait Cpp17AllocatorUnsafe: CopyConstructibleUnsafe {
    type ValueType: ZeroInitializationUnsafe;
    type SizeType: Copy + NumericLimits + Div<Output = Self::SizeType> + TryFrom<usize>;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate(this: LvalueRefUnsafe<Self>, n: Self::SizeType) -> *mut Self::ValueType;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `this`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(this: LvalueRefUnsafe<Self>, p: *mut Self::ValueType, n: Self::SizeType);

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn allocate_hint(
        this: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        _hint: *const ::libc::c_void,
    ) -> *mut Self::ValueType {
        unsafe { Self::allocate(this, n) }
    }

    /// # Safety
    /// `this` must refer to a live allocator.
    unsafe fn max_size(_this: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType {
        default_max_size::<Self::SizeType, Self::ValueType>()
    }

    /// # Safety
    /// `__return` is storage for an allocator, and `this` refers to a live one.
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        this: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { ConstructorUnsafe::construct(__return, (this,)) }
    }
}

pub trait Cpp17AllocatorConstructUnsafe<C, Args>: Sized {
    /// # Safety
    /// `this` refers to a live allocator, `p` is storage for a `C`, and `args` refer to live
    /// objects.
    unsafe fn construct(this: LvalueRefUnsafe<Self>, p: *mut C, args: Args) {
        unsafe { Self::construct_at(p, this, args) }
    }

    // C is not constructible from Args, and the class overrides `construct`.
    /// # Safety
    /// `__return` is storage for a `C`, `this` refers to a live allocator, and `args` refer to
    /// live objects.
    unsafe fn construct_at(__return: *mut C, _this: LvalueRefUnsafe<Self>, _args: Args) {
        unreachable!("C is not constructible from Args")
    }
}

pub trait Cpp17AllocatorDestroyUnsafe<C>: Sized {
    /// # Safety
    /// `this` refers to a live allocator, and `p` points to a live `C`.
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>, p: *mut C)
    where
        C: DestructibleUnsafe,
    {
        unsafe { C::destroy(LvalueRefUnsafe::bind(p)) }
    }
}

pub trait AllocatorTraitsUnsafe: Sized {
    type ValueType: ZeroInitializationUnsafe;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate(a: LvalueRefUnsafe<Self>, n: Self::SizeType) -> *mut Self::ValueType;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> *mut Self::ValueType;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn allocate_at_least(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<*mut Self::ValueType, Self::SizeType>;

    /// # Safety
    /// `p` must come from `allocate(n)` of an allocator equal to `a`, and its objects must
    /// be destroyed.
    unsafe fn deallocate(a: LvalueRefUnsafe<Self>, p: *mut Self::ValueType, n: Self::SizeType);

    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for a `C`, and `args` refer to live
    /// objects.
    unsafe fn construct<C, Args>(a: LvalueRefUnsafe<Self>, p: *mut C, args: Args)
    where
        Self: Cpp17AllocatorConstructUnsafe<C, Args>;

    /// # Safety
    /// `a` refers to a live allocator, and `p` points to a live `C`.
    unsafe fn destroy<C>(a: LvalueRefUnsafe<Self>, p: *mut C)
    where
        Self: Cpp17AllocatorDestroyUnsafe<C>,
        C: DestructibleUnsafe;

    /// # Safety
    /// `a` must refer to a live allocator.
    unsafe fn max_size(a: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType;

    /// # Safety
    /// `__return` is storage for an allocator, and `a` refers to a live one.
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRefUnsafe<Const<Self>>,
    );
}

impl<A: Cpp17AllocatorUnsafe> AllocatorTraitsUnsafe for A {
    type ValueType = A::ValueType;
    type SizeType = A::SizeType;
    type DifferenceType = A::DifferenceType;
    type PropagateOnContainerCopyAssignment = A::PropagateOnContainerCopyAssignment;
    type PropagateOnContainerMoveAssignment = A::PropagateOnContainerMoveAssignment;
    type PropagateOnContainerSwap = A::PropagateOnContainerSwap;
    type IsAlwaysEqual = A::IsAlwaysEqual;

    unsafe fn allocate(a: LvalueRefUnsafe<Self>, n: Self::SizeType) -> *mut Self::ValueType {
        unsafe { <A as Cpp17AllocatorUnsafe>::allocate(a, n) }
    }

    unsafe fn allocate_hint(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
        hint: *const ::libc::c_void,
    ) -> *mut Self::ValueType {
        unsafe { <A as Cpp17AllocatorUnsafe>::allocate_hint(a, n, hint) }
    }

    unsafe fn allocate_at_least(
        a: LvalueRefUnsafe<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<*mut Self::ValueType, Self::SizeType> {
        AllocationResult {
            ptr: unsafe { <A as Cpp17AllocatorUnsafe>::allocate(a, n) },
            count: n,
        }
    }

    unsafe fn deallocate(a: LvalueRefUnsafe<Self>, p: *mut Self::ValueType, n: Self::SizeType) {
        unsafe { <A as Cpp17AllocatorUnsafe>::deallocate(a, p, n) }
    }

    unsafe fn construct<C, Args>(a: LvalueRefUnsafe<Self>, p: *mut C, args: Args)
    where
        Self: Cpp17AllocatorConstructUnsafe<C, Args>,
    {
        unsafe { <Self as Cpp17AllocatorConstructUnsafe<C, Args>>::construct(a, p, args) }
    }

    unsafe fn destroy<C>(a: LvalueRefUnsafe<Self>, p: *mut C)
    where
        Self: Cpp17AllocatorDestroyUnsafe<C>,
        C: DestructibleUnsafe,
    {
        unsafe { <Self as Cpp17AllocatorDestroyUnsafe<C>>::destroy(a, p) }
    }

    unsafe fn max_size(a: LvalueRefUnsafe<Const<Self>>) -> Self::SizeType {
        unsafe { <A as Cpp17AllocatorUnsafe>::max_size(a) }
    }

    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { <A as Cpp17AllocatorUnsafe>::select_on_container_copy_construction(__return, a) }
    }
}

pub trait PropagateCopyAssignmentUnsafe<A> {
    /// # Safety
    /// `this` and `src` must refer to live allocators.
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: LvalueRefUnsafe<Const<A>>);
}

impl<A> PropagateCopyAssignmentUnsafe<A> for FalseType {
    unsafe fn propagate(_: LvalueRefUnsafe<A>, _: LvalueRefUnsafe<Const<A>>) {}
}

impl<A: CopyAssignableUnsafe> PropagateCopyAssignmentUnsafe<A> for TrueType {
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: LvalueRefUnsafe<Const<A>>) {
        unsafe { A::copy_assign(LvalueRefUnsafe::bind(this.as_ptr()), src) };
    }
}

pub trait PropagateMoveAssignmentUnsafe<A> {
    /// # Safety
    /// `this` and `src` must refer to live allocators.
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: RvalueRefUnsafe<A>);
}

impl<A> PropagateMoveAssignmentUnsafe<A> for FalseType {
    unsafe fn propagate(_: LvalueRefUnsafe<A>, _: RvalueRefUnsafe<A>) {}
}

impl<A: MoveAssignableUnsafe> PropagateMoveAssignmentUnsafe<A> for TrueType {
    unsafe fn propagate(this: LvalueRefUnsafe<A>, src: RvalueRefUnsafe<A>) {
        unsafe { A::move_assign(LvalueRefUnsafe::bind(this.as_ptr()), src) };
    }
}

pub trait PropagateSwapUnsafe<A> {
    /// # Safety
    /// `this` and `other` must refer to live allocators.
    unsafe fn propagate(this: LvalueRefUnsafe<A>, other: LvalueRefUnsafe<A>);
}

impl<A> PropagateSwapUnsafe<A> for FalseType {
    unsafe fn propagate(_: LvalueRefUnsafe<A>, _: LvalueRefUnsafe<A>) {}
}

impl<A: SwappableUnsafe> PropagateSwapUnsafe<A> for TrueType {
    unsafe fn propagate(this: LvalueRefUnsafe<A>, other: LvalueRefUnsafe<A>) {
        unsafe { A::swap(this, other) };
    }
}

pub trait AllocatorsEqualUnsafe<A> {
    /// # Safety
    /// `a` and `b` must refer to live allocators.
    unsafe fn equal(a: LvalueRefUnsafe<Const<A>>, b: LvalueRefUnsafe<Const<A>>) -> bool;
}

impl<A> AllocatorsEqualUnsafe<A> for TrueType {
    unsafe fn equal(_: LvalueRefUnsafe<Const<A>>, _: LvalueRefUnsafe<Const<A>>) -> bool {
        true
    }
}

impl<A: Cpp17EqualityComparableUnsafe> AllocatorsEqualUnsafe<A> for FalseType {
    unsafe fn equal(a: LvalueRefUnsafe<Const<A>>, b: LvalueRefUnsafe<Const<A>>) -> bool {
        unsafe { A::is_equal(a, b) }
    }
}
